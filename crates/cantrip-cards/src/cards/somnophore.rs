use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Tap target creature that player controls. That creature doesn't untap during its controller's untap step for as long as this
/// creature remains on the battlefield" (CR 701.26a, 502.3, 611.2b): the creature is tapped, and an effect of this creature keeps it
/// tapped in each untap step of its controller's until this creature leaves the battlefield (`Duration::WhileSourceOnBattlefield`).
/// If this creature is already gone, the target is still tapped, but nothing holds it (CR 611.2b).
/// Whether it is a legal target is checked once, before the tap may give it hexproof (CR 608.2b).
fn tap_that_creature_while_this_remains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::tap_targets(g, item)?;
    g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::WhileSourceOnBattlefield);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage_to_a_player),
        tap_that_creature_while_this_remains,
        "Whenever this creature deals damage to a player, tap target creature that player controls. That creature doesn't untap during its controller's untap step for as long as this creature remains on the battlefield.",
    )
    .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::SOMNOPHORE
};
