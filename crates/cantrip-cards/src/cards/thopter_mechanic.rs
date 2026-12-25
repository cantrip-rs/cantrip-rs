use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            effects::plus_one_counter_on_this,
            "Whenever you draw your second card each turn, put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::THIS_DIES,
            tokens::create_a_thopter,
            "When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
    ],
    ..oracle::THOPTER_MECHANIC
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
