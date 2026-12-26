use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a shield counter on target attacking creature" (CR 122.1c), then "Until end of turn, it gains ..." (CR 611.2c, 613.1f):
/// the granted triggered ability (the delayed one below) is fixed to the creature as this resolves. Nothing happens if the
/// creature is gone.
fn shield_and_grant_trigger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Shield, 1);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
    Ok(())
}

/// "Remove a shield counter from it. If you do, draw a card." (CR 122.1c): the counter comes off the creature that dealt the
/// damage; the draw happens only if one was removed. The draw is the creature's controller's.
fn remove_shield_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.remove_counters(item.object, CounterKind::Shield, 1) > 0 {
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        shield_and_grant_trigger,
        "Whenever you attack, put a shield counter on target attacking creature. Until end of turn, it gains \"Whenever this creature deals combat damage to a player, remove a shield counter from it. If you do, draw a card.\" (If a creature with a shield counter on it would be dealt damage or destroyed, remove a shield counter from it instead.)",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        remove_shield_then_draw,
        "Whenever this creature deals combat damage to a player, remove a shield counter from it. If you do, draw a card.",
    )],
    ..oracle::FAMILYS_FAVOR
};
