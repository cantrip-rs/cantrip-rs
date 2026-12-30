use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // The counter is part of the cost, from any creature you control, this one too (CR 118.3, 122.1).
        cost("{B/G}").and(remove_kind_counters_among(CounterKind::MinusOne, 1, targets::filters::creature)),
        effects::this_gets::<3, 3>,
        "{B/G}, Remove a -1/-1 counter from a creature you control: This creature gets +3/+3 until end of turn.",
    )],
    ..oracle::QUILLSPIKE
};
