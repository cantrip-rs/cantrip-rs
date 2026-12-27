use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens, zone_cast_from};
use cantrip_oracle as oracle;

/// "Create five 1/1 white Human creature tokens. If this spell was cast from a graveyard, create ten of those tokens instead."
/// (CR 111.1; CR 601.2a for the zone it was cast from).
fn increasing_devotion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if zone_cast_from(g, item.object) == Some(ZoneKind::Graveyard) {
        tokens::create_humans::<10>(g, item)
    } else {
        tokens::create_humans::<5>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], increasing_devotion),
    ways: &[flashback::way(cost("{7}{W}{W}"), "Flashback {7}{W}{W}")],
    ..oracle::INCREASING_DEVOTION
};
