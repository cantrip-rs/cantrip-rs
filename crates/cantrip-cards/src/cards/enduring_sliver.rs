use cantrip_api::*;
use cantrip_mechanics::{lands, outlast, statics};
use cantrip_oracle as oracle;

/// Outlast {2} (CR 702.107), and "Other Sliver creatures you control have outlast {2}." (CR 613.1f): the ability each of them has is its
/// own, so its {T} taps that creature and the counter goes on it.
pub static CARD: CardDef = CardDef {
    abilities: &[outlast::ability("{2}", "Outlast {2} ({2}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)")],
    delayed: &[outlast::ability("{2}", "Outlast {2}")],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Other Sliver creatures you control have outlast {2}.",
    )],
    ..oracle::ENDURING_SLIVER
};
