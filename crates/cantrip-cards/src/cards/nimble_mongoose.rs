use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_threshold, plus_pt};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c) is one static ability of the power and toughness layer (CR 613.4c), its condition asked again whenever
/// characteristics are computed (CR 611.3a). Shroud is a printed keyword.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_pt::<2, 2>,
        "Threshold \u{2014} This creature gets +2/+2 as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::NIMBLE_MONGOOSE
};
