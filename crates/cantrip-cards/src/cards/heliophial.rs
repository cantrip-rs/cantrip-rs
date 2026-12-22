use cantrip_api::*;
use cantrip_mechanics::{damage_target, sunburst, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        cost("{2}").and(SACRIFICE_THIS),
        // CR 608.2h: sacrificed for the cost, it is read as it last was on the battlefield.
        |g, item| {
            let amount = g.obj(item.object).counters(CounterKind::Charge) as u32;
            damage_target(g, item, 0, amount);
            Ok(())
        },
        "{2}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::HELIOPHIAL
};
