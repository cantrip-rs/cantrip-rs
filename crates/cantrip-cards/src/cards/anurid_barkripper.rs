use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_threshold, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_pt::<2, 2>,
        "Threshold \u{2014} This creature gets +2/+2 as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::ANURID_BARKRIPPER
};
