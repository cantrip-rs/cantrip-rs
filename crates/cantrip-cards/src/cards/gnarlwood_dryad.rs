use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_delirium, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            itself_with_delirium,
            plus_pt::<2, 2>,
            "Delirium \u{2014} This creature gets +2/+2 as long as there are four or more card types among cards in your graveyard.",
        ),
    ],
    ..oracle::GNARLWOOD_DRYAD
};
