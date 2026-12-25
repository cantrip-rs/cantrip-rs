use cantrip_api::*;
use cantrip_mechanics::{history, populate, tokens, triggers::{THIS_ENTERS, YOUR_END_STEP}};
use cantrip_oracle as oracle;

/// Morbid (CR 603.2, 603.4): the end-step trigger checks "a creature died this turn" as it triggers and again on resolution.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_white_flying_spirit, "When this enchantment enters, create a 1/1 white Spirit creature token with flying."),
        triggered(
            YOUR_END_STEP,
            populate::populate,
            "Morbid — At the beginning of your end step, if a creature died this turn, populate. (Create a token that's a copy of a creature token you control.)",
        )
        .condition(history::a_creature_died_this_turn),
    ],
    ..oracle::MUSTER_THE_DEPARTED
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
