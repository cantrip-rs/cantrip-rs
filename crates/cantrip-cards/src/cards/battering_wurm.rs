use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::bloodthirst, combat::power_less_than_its_cant_block_it};
use cantrip_oracle as oracle;

/// "Creatures with power less than this creature's power can't block it" (CR 509.1b): the power it has now, as the block is declared.
pub static CARD: CardDef = CardDef {
    abilities: &[bloodthirst::<1>()],
    block_rules: &[power_less_than_its_cant_block_it],
    ..oracle::BATTERING_WURM
};
