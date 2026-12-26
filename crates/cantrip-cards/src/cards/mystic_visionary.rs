use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, itself_with_threshold};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c) is one static ability of the ability layer (CR 613.1f), its condition asked again whenever
/// characteristics are computed (CR 611.3a).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_with_threshold,
        have_flying,
        "Threshold \u{2014} This creature has flying as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::MYSTIC_VISIONARY
};
