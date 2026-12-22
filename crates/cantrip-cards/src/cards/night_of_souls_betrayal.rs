use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, statics::all_creatures, statics::plus_pt::<-1, -1>, "All creatures get -1/-1."),
    ],
    ..oracle::NIGHT_OF_SOULS_BETRAYAL
};
