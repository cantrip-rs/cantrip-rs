use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike, Keyword::Deathtouch]).0 }>,
        "Whenever this creature attacks, creatures you control gain first strike and deathtouch until end of turn.",
    )],
    ..oracle::ANKLE_SHANKER
};
