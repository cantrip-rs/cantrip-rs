use cantrip_api::*;
use cantrip_mechanics::statics::{have_deathtouch, itself_with_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Black, Color::Green]), "{T}: Add {B} or {G}.")],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_delirium,
        have_deathtouch,
        "Delirium \u{2014} This creature has deathtouch as long as there are four or more card types among cards in your graveyard.",
    )],
    ..oracle::DEATHCAP_CULTIVATOR
};
