use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::attacking_creatures_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike]).0 }>,
        "Whenever this creature attacks, attacking creatures gain first strike until end of turn.",
    )],
    ..oracle::CHIEFTAIN_EN_DAL
};
