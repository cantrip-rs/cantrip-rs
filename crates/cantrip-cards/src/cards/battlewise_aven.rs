use cantrip_api::*;
use cantrip_mechanics::statics::{have_first_strike, itself_with_threshold, plus_pt};
use cantrip_oracle as oracle;

const THRESHOLD: &str = "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has first strike.";

/// Threshold (CR 207.2c) is one effect in two layers: first strike in the ability layer (CR 613.1f), then +1/+1 in the power and
/// toughness layer (CR 613.4c), which continues it (CR 613.6). Its condition is asked again whenever characteristics are computed
/// (CR 611.3a).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_with_threshold, have_first_strike, THRESHOLD),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<1, 1>, THRESHOLD).continues(),
    ],
    ..oracle::BATTLEWISE_AVEN
};
