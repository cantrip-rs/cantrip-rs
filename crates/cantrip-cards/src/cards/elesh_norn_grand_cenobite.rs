use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_you_control, plus_pt, your_opponents_creatures};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, other_creatures_you_control, plus_pt::<2, 2>, "Other creatures you control get +2/+2."),
        static_ability(Layer::PtModify, your_opponents_creatures, plus_pt::<-2, -2>, "Creatures your opponents control get -2/-2."),
    ],
    ..oracle::ELESH_NORN_GRAND_CENOBITE
};
