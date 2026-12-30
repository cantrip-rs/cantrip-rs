use cantrip_api::*;
use cantrip_mechanics::lands::TAP_FOR_THE_CHOSEN_COLOR;
use cantrip_mechanics::mana;
use cantrip_mechanics::statics::{plus_pt, your_creatures_of_the_chosen_color};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::aura_enters_choosing_a_color),
    abilities: &[TAP_FOR_THE_CHOSEN_COLOR],
    statics: &[static_ability(Layer::PtModify, your_creatures_of_the_chosen_color, plus_pt::<1, 0>, "Creatures you control of the chosen color get +1/+0.")],
    ..oracle::HERALDIC_BANNER
};
