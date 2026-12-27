use cantrip_api::*;
use cantrip_mechanics::{effects, haste_until_end_of_turn, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. Until end of turn, it gains haste and "Whenever this
/// creature deals combat damage to a player or battle, create a Treasure token."" (CR 611.2a, 613.1b, 613.1f, 702.10): the haste and
/// the granted ability, the card's delayed ability 0, are one instruction. Nothing at all if the target is no longer legal (CR 608.2b).
fn steal_untap_and_grant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = effects::gain_control_and_untap(g, item, Duration::EndOfTurn) else { return Ok(()) };
    let granted = EffectKind::AddAbility(AbilityRef::delayed(g.card_id(&CARD), 0));
    instruction(g, |g| {
        haste_until_end_of_turn(g, item.object, creature);
        g.add_effect(item.object, creature, granted, Duration::EndOfTurn);
    });
    Ok(())
}

/// The granted trigger (CR 510.2, 603.2c, 111.10a) is controlled by whoever controls the creature as it deals the damage, not by its
/// owner, and that player gets the Treasure.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], steal_untap_and_grant),
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT,
        tokens::create_a_treasure,
        "Whenever this creature deals combat damage to a player or battle, create a Treasure token.",
    )],
    ..oracle::FURNACE_REINS
};
