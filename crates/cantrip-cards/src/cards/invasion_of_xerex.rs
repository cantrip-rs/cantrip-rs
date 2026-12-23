use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_creatures_you_control,
        "Vertex Paladin's power and toughness are each equal to the number of creatures you control.",
    )
    .lost_pt(0, 0)],
    ..oracle::VERTEX_PALADIN
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this Siege enters, return up to one target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE.optional()])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_XEREX
};
