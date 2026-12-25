use cantrip_api::*;
use cantrip_mechanics::{damage_target, goad, targets};
use cantrip_oracle as oracle;

/// "Bjorna, Nightfall Alchemist deals 1 damage to target creature. Goad that creature." (CR 120.3, 608.2b, 701.15a): the damage
/// is dealt first, and the goad is a sentence of its own after it (CR 608.2c). "That creature" is the target as the ability
/// resolves (CR 608.2b), so a creature the damage killed is gone and is not goaded (CR 400.7), while one the damage was
/// prevented from still is.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    damage_target(g, item, 0, 1);
    goad::goad(g, item, creature);
    Ok(())
}

/// "{T}, Sacrifice an artifact" (CR 602.2, 701.21): the artifact is sacrificed as a cost, and Bjorna taps. "Partner—Friends
/// forever" (CR 702.124i) is characteristics only, as for Rograkh: it modifies deck construction in the Commander variant and
/// does nothing in play; the engine has no command zone, so it is not played out.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(sacrifice(1, targets::filters::artifact)), effect, "{T}, Sacrifice an artifact: Bjorna, Nightfall Alchemist deals 1 damage to target creature. Goad that creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)")
        .targets(&[targets::CREATURE])],
    ..oracle::BJORNA_NIGHTFALL_ALCHEMIST
};
