use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, hand, triggers};
use cantrip_oracle as oracle;

const RETURN: Question = Question::new(
    "ReturnToBattlefieldAttacking",
    "return {subject} from your graveyard to the battlefield tapped and attacking?",
    "",
    "Return it",
    "Leave it",
);

/// "You may return it to the battlefield tapped and attacking" (CR 508.4): attacking what its controller chooses, or just tapped
/// with nothing to attack. No longer in the graveyard as the ability resolves, it is not asked for (CR 400.7, 603.4).
fn may_return_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_enter(g, item.controller, item.object, &[(item.object, item.controller)], Purpose::Ask(&RETURN))? {
        hand::put_tapped_and_attacking(g, item.object, item.controller, item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::your_commander_deals_combat_damage_to_a_player),
            effects::plus_one_counter_on_this,
            "Whenever your commander deals combat damage to a player, put a +1/+1 counter on Jocasta.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_your_commander),
            may_return_attacking,
            "Whenever you attack with your commander, if this card is in your graveyard, you may return it to the battlefield tapped and attacking.",
        )
        .once_per_batch()
        .condition(graveyards::this_card_is_in_your_graveyard)
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::JOCASTA_AUTOMATON_AVENGER
};
