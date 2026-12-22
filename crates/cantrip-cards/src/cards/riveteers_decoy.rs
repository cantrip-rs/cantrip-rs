use cantrip_api::*;
use cantrip_mechanics::{blitz, combat};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    ways: &[blitz::way(mana("{3}{G}"), "Blitz {3}{G}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::RIVETEERS_DECOY
};
