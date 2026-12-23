use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::attacking_creatures_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>,
        "Whenever this creature attacks, attacking creatures gain trample until end of turn.",
    )],
    ..oracle::FANGREN_PATHCUTTER
};
