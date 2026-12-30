use cantrip_api::*;
use cantrip_mechanics::statics::{have_first_strike, itself_with_delirium, plus_pt};
use cantrip_oracle as oracle;

const TEXT: &str = "Delirium \u{2014} This creature gets +1/+0 and has first strike as long as there are four or more card types among cards in your graveyard.";

/// One sentence in two layers (CR 613.1f, 613.4c): the second part continues the first (CR 613.6).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_with_delirium, have_first_strike, TEXT),
        static_ability(Layer::PtModify, itself_with_delirium, plus_pt::<1, 0>, TEXT).continues(),
    ],
    ..oracle::PARANOID_PARISH_BLADE
};
