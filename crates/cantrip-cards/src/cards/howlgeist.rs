use cantrip_api::*;
use cantrip_mechanics::combat::power_less_than_its_cant_block_it;
use cantrip_mechanics::undying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Creatures with power less than this creature's power can't block it."
    block_rules: &[power_less_than_its_cant_block_it],
    // "Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"
    abilities: &[undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)")],
    ..oracle::HOWLGEIST
};
