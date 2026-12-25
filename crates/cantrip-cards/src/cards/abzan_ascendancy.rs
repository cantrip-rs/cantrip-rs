use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::plus_one_counter_on_each_creature_you_control,
            "When this enchantment enters, put a +1/+1 counter on each creature you control.",
        ),
        triggered(
            triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
            tokens::create_a_white_flying_spirit,
            "Whenever a nontoken creature you control dies, create a 1/1 white Spirit creature token with flying.",
        ),
    ],
    ..oracle::ABZAN_ASCENDANCY
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
