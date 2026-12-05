use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, your_creatures};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Creatures you control have haste." (CR 702.10, a static ability granting a keyword in layer 6; it gives the Wanderer
/// itself haste too, the rulings.) "Cascade, cascade" (CR 702.85a): two instances, each triggering separately when the
/// spell is cast (CR 702.85c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        triggers::CASCADE,
    ],
    statics: &[static_ability(Layer::Ability, your_creatures, have_haste, "Creatures you control have haste.")],
    ..oracle::MAELSTROM_WANDERER
};
