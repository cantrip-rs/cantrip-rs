use cantrip_api::*;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// "Target Plains or Island" (CR 115.1, 205.3i): a permanent on the battlefield with the land type Plains or Island.
fn plains_or_island(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Plains, Subtype::Island])
}

/// "Destroy target Plains or Island. Cryoclasm deals 3 damage to that land's controller." (CR 608.2h)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(plains_or_island)], lands::destroy_target_then_damage_its_controller::<3>),
    ..oracle::CRYOCLASM
};
