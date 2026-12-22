use cantrip_api::*;
use cantrip_mechanics::{effects, persist};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{W/B}{W/B}{W/B}"),
            effects::this_gets::<3, 3>,
            "{W/B}{W/B}{W/B}: This creature gets +3/+3 until end of turn.",
        ),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::RESTLESS_APPARITION
};
