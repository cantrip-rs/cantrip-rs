use cantrip_api::*;
use cantrip_mechanics::statics::{have_trample, itself_with_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_with_delirium,
        have_trample,
        "Delirium \u{2014} This creature has trample as long as there are four or more card types among cards in your graveyard.",
    )],
    ..oracle::KESSIG_DIRE_SWINE
};
