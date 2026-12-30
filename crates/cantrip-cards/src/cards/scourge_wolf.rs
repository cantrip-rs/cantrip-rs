use cantrip_api::*;
use cantrip_mechanics::statics::{have_double_strike, itself_with_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            itself_with_delirium,
            have_double_strike,
            "Delirium \u{2014} This creature has double strike as long as there are four or more card types among cards in your graveyard.",
        ),
    ],
    ..oracle::SCOURGE_WOLF
};
