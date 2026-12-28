use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{R}, {T}, Discard a card: Destroy target Wall." (CR 602.2, 701.8, 701.9a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}").and(TAP).and(discard_cards(1)), effects::destroy_first_target, "{R}, {T}, Discard a card: Destroy target Wall.")
        .targets(&[targets::WALL])],
    ..oracle::BLASTER_MAGE
};
