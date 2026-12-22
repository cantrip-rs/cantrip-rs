use cantrip_api::*;
use cantrip_mechanics::{double, sunburst};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        TAP,
        |g, item| {
            double::counters(g, &[item.object], CounterKind::PlusOne);
            Ok(())
        },
        "{T}: Double the number of +1/+1 counters on this creature.",
    )],
    ..oracle::SOLARION
};
