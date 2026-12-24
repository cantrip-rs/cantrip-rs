use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
        |g, item| {
            effects::plus_one_counter_on_this(g, item)?;
            effects::gain_life(g, item, 1)
        },
        "Whenever a creature an opponent controls dies, put a +1/+1 counter on Grandmother Ravi Sengir and you gain 1 life.",
    )],
    ..oracle::GRANDMOTHER_RAVI_SENGIR
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::damage_target_and_gain_life(g, item, 3, 3),
        "When this Siege enters, it deals 3 damage to any other target and you gain 3 life.",
    )
    .targets(&[targets::ANY_OTHER_TARGET])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_ULGROTHA
};
