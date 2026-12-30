use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{plus_pt, your_creatures_of_the_chosen_color};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_of_the_chosen_color,
        plus_pt::<1, 1>,
        "Creatures you control of the chosen color get +1/+1.",
    )],
    ..oracle::HALL_OF_TRIUMPH
};
