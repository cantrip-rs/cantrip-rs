use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{R}, {T}, Discard a card: Destroy target land." (CR 602.2, 701.8, 701.9a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}").and(TAP).and(discard_cards(1)), effects::destroy_first_target, "{2}{R}, {T}, Discard a card: Destroy target land.")
        .targets(&[targets::LAND])],
    ..oracle::SEISMIC_MAGE
};
