use cantrip_api::*;
use cantrip_mechanics::{extort, statics};
use cantrip_oracle as oracle;

/// "Other creatures you control have extort." (CR 613.1f, 702.101a): a static ability in layer 6 grants the extort trigger to each
/// other creature you control, each instance triggering separately (CR 702.101b). The triggered
/// ability a static ability grants is listed under `delayed`.
pub static CARD: CardDef = CardDef {
    abilities: &[extort::EXTORT],
    delayed: &[extort::EXTORT],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_you_control,
        statics::grant_delayed_ability,
        "Other creatures you control have extort. (If a creature has multiple instances of extort, each triggers separately.)",
    )],
    ..oracle::PONTIFF_OF_BLIGHT
};
