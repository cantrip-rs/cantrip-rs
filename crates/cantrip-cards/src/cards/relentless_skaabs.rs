use cantrip_api::*;
use cantrip_mechanics::{targets, undying};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    additional_cost: Some(exile_from_graveyard_of(1, targets::filters::creature)),
    abilities: &[undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)")],
    ..oracle::RELENTLESS_SKAABS
};
