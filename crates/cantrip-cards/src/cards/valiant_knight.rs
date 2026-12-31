use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>,
        statics::plus_pt::<1, 1>,
        "Other Knights you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{3}{W}{W}"),
        effects::of_subtype_you_control_gain_until_end_of_turn::<{ lands::sub(Subtype::Knight) }, { Keywords::of(&[Keyword::DoubleStrike]).0 }>,
        "{3}{W}{W}: Knights you control gain double strike until end of turn.",
    )],
    ..oracle::VALIANT_KNIGHT
};
