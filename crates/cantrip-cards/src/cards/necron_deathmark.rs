use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy up to one target creature and target player mills three cards." (CR 701.8a, 701.17a, 608.2b): each target is judged on
/// its own as this resolves, so the mill happens with the creature gone and the creature is destroyed with the player gone.
fn destroy_and_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.destroy_all(&[creature]);
    }
    if let Some(player) = targets::player(g, item, 1) {
        g.mill(player, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        destroy_and_mill,
        "Synaptic Disintegrator \u{2014} When this creature enters, destroy up to one target creature and target player mills three cards.",
    )
    .targets(&[targets::CREATURE.optional(), targets::PLAYER])],
    ..oracle::NECRON_DEATHMARK
};
