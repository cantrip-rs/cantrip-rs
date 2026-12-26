use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::permanent_you_control_turned_face_up),
        |g, item| effects::draw(g, item, 1),
        "Whenever a permanent you control is turned face up, draw a card.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::face_down_creatures_you_control,
        statics::plus_pt::<0, 1>,
        "Face-down creatures you control get +0/+1.",
    )],
    ..oracle::SECRET_PLANS
};
