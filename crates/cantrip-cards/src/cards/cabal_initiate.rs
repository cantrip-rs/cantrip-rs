use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{itself_with_threshold, plus_pt};
use cantrip_oracle as oracle;

/// "Discard a card" is the whole cost (CR 602.2b, 701.9a). Threshold (CR 207.2c) is one static ability of the power and toughness
/// layer (CR 613.4c).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(discard_cards(1), effects::this_gains_lifelink, "Discard a card: This creature gains lifelink until end of turn.")],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_pt::<1, 2>,
        "Threshold \u{2014} This creature gets +1/+2 as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::CABAL_INITIATE
};
