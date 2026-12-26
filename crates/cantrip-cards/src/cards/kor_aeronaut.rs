use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{W}")),
    abilities: &[triggered(THIS_ENTERS, effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>, "When this creature enters, if it was kicked, target creature gains flying until end of turn.")
        .targets(&[targets::CREATURE])
        .condition(kicker::was_kicked)],
    ..oracle::KOR_AERONAUT
};
