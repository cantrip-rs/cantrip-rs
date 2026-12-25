use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "LoseMana",
    "have defending player activate a mana ability of each land they control and lose all unspent mana?",
    "If you do, this creature assigns no combat damage this turn, and you add that much {C} at your next main phase",
    "Take their mana",
    "Don't",
)
.no_default();

/// "You may have defending player activate a mana ability of each land they control and lose all unspent mana. If you do, this creature
/// assigns no combat damage this turn and at the beginning of your next main phase this turn, you add an amount of {C} equal to the
/// amount of mana that player lost this way" (CR 508.5, 106.4, 510.1a). All of the player's unspent mana is lost and counted, what they
/// had before the lands were tapped included; they may spend none of it in between, having no priority. The amount is carried by the
/// delayed ability (CR 603.7), the card's delayed ability 0, so it does not matter what becomes of this creature.
fn may_have_defending_player_lose_their_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.defending_player(item.object) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    lands::activate_a_mana_ability_of_each_land(g, player, item.object)?;
    let lost = g.empty_mana_pool(player).total();
    g.end_sentence();
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::NoCombatDamageAssignment, Duration::EndOfTurn);
    });
    g.delayed_trigger_carrying(
        DelayedWhen::NextThisTurn,
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::None,
        ChosenValue::Number(lost),
    );
    Ok(())
}

/// "You add an amount of {C} equal to the amount of mana that player lost this way": the number the ability carries.
fn add_that_much_colorless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(ChosenValue::Number(amount)) = item.chosen {
        g.add_mana(item.controller, Mana::C, amount);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        may_have_defending_player_lose_their_mana,
        "Whenever this creature attacks and isn't blocked, you may have defending player activate a mana ability of each land they control and lose all unspent mana. If you do, this creature assigns no combat damage this turn and at the beginning of your next main phase this turn, you add an amount of {C} equal to the amount of mana that player lost this way.",
    )],
    delayed: &[triggered(
        triggers::EACH_OF_YOUR_MAIN_PHASES,
        add_that_much_colorless,
        "at the beginning of your next main phase this turn, you add an amount of {C} equal to the amount of mana that player lost this way.",
    )
    .produces_mana()],
    ..oracle::PYGMY_HIPPO
};
