use cantrip_api::*;
use cantrip_mechanics::{effects, persist, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U}").and(SACRIFICE_THIS),
            effects::counter_first_target,
            "{U}, Sacrifice this creature: Counter target noncreature spell.",
        )
        .targets(&[targets::NONCREATURE_SPELL]),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::GLEN_ELENDRA_ARCHMAGE
};
