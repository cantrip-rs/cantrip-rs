use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        effects::plus_one_counter_on_each_other_creature_you_control_which_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>,
        "Whenever Spider-Man enters or attacks, put a +1/+1 counter on each other creature you control. Those creatures gain trample until end of turn.",
    )],
    ..oracle::SPIDER_MAN_MILES_MORALES
};
