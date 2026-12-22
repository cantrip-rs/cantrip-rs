use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, undying};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Menace]).0 }>,
            "Whenever this creature attacks, creatures you control gain menace until end of turn. (They can't be blocked except by two or more creatures.)",
        ),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::PYREHEART_WOLF
};
