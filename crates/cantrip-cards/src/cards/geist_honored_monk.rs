use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_white_flying_spirits::<2>,
        "When this creature enters, create two 1/1 white Spirit creature tokens with flying.",
    )],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_creatures_you_control,
        "Geist-Honored Monk's power and toughness are each equal to the number of creatures you control.",
    )
    .lost_pt(0, 0)],
    ..oracle::GEIST_HONORED_MONK
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
