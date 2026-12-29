use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(measured(&pay::chosen::SACRIFICE, filters::land)),
        effects::x_plus_one_counters_on_this,
        "{T}, Sacrifice X lands: Put X +1/+1 counters on this creature.",
    )],
    ..oracle::COPPER_LEAF_ANGEL
};
