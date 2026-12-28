use cantrip_api::*;
use cantrip_mechanics::{dash, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_human_knights::<2>,
        "When this creature enters, create two 2/2 red Human Knight creature tokens with trample and haste.",
    )],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{4}{R}{W}"), "Dash {4}{R}{W}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::RIDERS_OF_ROHAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_KNIGHT];
