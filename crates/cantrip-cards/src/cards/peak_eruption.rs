use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Target Mountain" (CR 115.1, 205.3i): a permanent on the battlefield with the land type Mountain.
fn mountain(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Mountain])
}

/// "Destroy target Mountain. Peak Eruption deals 3 damage to that land's controller." (CR 608.2h): the player who controls the land
/// as the damage is dealt, or who last controlled it once it has left the battlefield. With its target gone the spell doesn't resolve
/// (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    g.damage(item.object, Target::Player(g.controller(land)), 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(mountain)], effect),
    ..oracle::PEAK_ERUPTION
};
