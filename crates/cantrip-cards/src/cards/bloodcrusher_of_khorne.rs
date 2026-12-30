use cantrip_api::*;
use cantrip_mechanics::statics::{have_trample, other_creatures_you_control};
use cantrip_oracle as oracle;

/// "Devastating Charge — Other creatures you control have trample." (CR 702.19, 613.1f, layer 6): every creature under the source's
/// controller's control but this one. The keyword on the creature itself is in the JSON.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        other_creatures_you_control,
        have_trample,
        "Devastating Charge — Other creatures you control have trample.",
    )],
    ..oracle::BLOODCRUSHER_OF_KHORNE
};
