use cantrip_api::*;
use cantrip_mechanics::{effects, exert, triggers::YOU_EXERT_A_CREATURE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exert::may_exert_as_it_attacks("You may exert this creature as it attacks."),
        triggered(
            YOU_EXERT_A_CREATURE,
            |g, item| effects::damage_each_opponent_and_gain_life(g, item, 1),
            "Whenever you exert a creature, this creature deals 1 damage to each opponent and you gain 1 life.",
        ),
    ],
    ..oracle::RESOLUTE_SURVIVORS
};
