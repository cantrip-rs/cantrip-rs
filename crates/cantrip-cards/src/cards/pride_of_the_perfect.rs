use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{plus_pt, your_of_subtype};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_of_subtype::<{ lands::sub(Subtype::Elf) }>, plus_pt::<2, 0>, "Elves you control get +2/+0.")],
    ..oracle::PRIDE_OF_THE_PERFECT
};
