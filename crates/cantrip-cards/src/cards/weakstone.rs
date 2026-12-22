use cantrip_api::*;
use cantrip_mechanics::statics::{attacking_creatures, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            attacking_creatures,
            plus_pt::<-1, 0>,
            "Attacking creatures get -1/-0.",
        ),
    ],
    ..oracle::WEAKSTONE
};
