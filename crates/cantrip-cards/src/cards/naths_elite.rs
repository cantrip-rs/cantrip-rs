use cantrip_api::*;
use cantrip_mechanics::{clash, combat, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    block_requirements: &[combat::all_creatures_able_to_block_this_do_so],
    abilities: &[triggered(THIS_ENTERS, clash::grow_if_you_win, "When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature.")],
    ..oracle::NATHS_ELITE
};
