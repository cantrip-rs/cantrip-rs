use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        cost("{1}").and(remove_counters(CounterKind::PlusOne, 4)),
        |g, item| {
            effects::target_player_draws(g, item, 0, 3);
            Ok(())
        },
        "{1}, Remove four +1/+1 counters from this creature: Target player draws three cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::ETCHED_ORACLE
};
