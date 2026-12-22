use cantrip_api::*;
use cantrip_mechanics::{blitz, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, tokens::create_a_treasure, "When this creature dies, create a Treasure token."),
    ],
    ways: &[blitz::way(mana("{2}{R}"), "Blitz {2}{R}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::RIVETEERS_REQUISITIONER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
