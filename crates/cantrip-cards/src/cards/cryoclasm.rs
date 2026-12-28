use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Target Plains or Island" (CR 115.1, 205.3i): a permanent on the battlefield with the land type Plains or Island.
fn plains_or_island(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Plains, Subtype::Island])
}

/// "Destroy target Plains or Island. Cryoclasm deals 3 damage to that land's controller." (CR 608.2h): the player who controls the land
/// as the damage is dealt, or who last controlled it once it has left the battlefield. With its target gone the spell doesn't resolve
/// (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    g.damage(item.object, Target::Player(g.controller(land)), 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(plains_or_island)], effect),
    ..oracle::CRYOCLASM
};
