use cantrip_api::*;
use cantrip_mechanics::statics::{have_trample, itself_with_delirium, plus_pt};
use cantrip_oracle as oracle;

const TEXT: &str = "Delirium \u{2014} This creature gets +1/+1 and has trample as long as there are four or more card types among cards in your graveyard.";

/// One sentence in two layers (CR 613.1f, 613.4c): the second part continues the first (CR 613.6).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_with_delirium, have_trample, TEXT),
        static_ability(Layer::PtModify, itself_with_delirium, plus_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::BACKWOODS_SURVIVALISTS
};
