use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::other_creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>,
        "Whenever this creature attacks, other creatures you control gain double strike until end of turn.",
    )],
    ..oracle::GORING_CERATOPS
};
