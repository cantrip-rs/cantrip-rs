use cantrip_api::*;
use cantrip_mechanics::{effects, encore, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature gains flying and 'Whenever this creature deals combat damage to a player, draw that many cards' until end of
/// turn" (CR 611.2a, 613.1f): a single grant, so one instruction. The draw is the creature's own trigger, so whoever controls the
/// creature draws. It is the second delayed ability, because the encore sacrifice must stay first.
fn grant_flying_and_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let draw = AbilityRef::delayed(g.card_id(&CARD), 1);
    instruction(g, |g| {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Flying);
        g.add_effect(item.object, creature, EffectKind::AddAbility(draw), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            grant_flying_and_draw_that_many,
            "When this creature enters, target creature gains flying and \"Whenever this creature deals combat damage to a player, draw that many cards\" until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        encore::ability(
            mana("{7}{U}{U}"),
            "Encore {7}{U}{U} ({7}{U}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[
        encore::SACRIFICE,
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, effects::draw_that_many, "Whenever this creature deals combat damage to a player, draw that many cards.").damage_amount(),
    ],
    ..oracle::SUBTERFUGE
};
