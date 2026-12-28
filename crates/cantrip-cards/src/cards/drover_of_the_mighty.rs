use cantrip_api::*;
use cantrip_mechanics::{
    lands,
    statics::{itself_while_you_control_a, plus_pt},
};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    statics: &[static_ability(
        Layer::PtModify,
        itself_while_you_control_a::<{ lands::sub(Subtype::Dinosaur) }>,
        plus_pt::<2, 2>,
        "This creature gets +2/+2 as long as you control a Dinosaur.",
    )],
    ..oracle::DROVER_OF_THE_MIGHTY
};
