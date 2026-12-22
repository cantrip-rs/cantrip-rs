use cantrip_api::*;
use cantrip_mechanics::statics::itself_with_life_at_least;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, itself_with_life_at_least::<25>, plus_pt::<4, 4>, "This creature gets +4/+4 as long as you have 25 or more life."),
    ],
    ..oracle::DIVINITY_OF_PRIDE
};
