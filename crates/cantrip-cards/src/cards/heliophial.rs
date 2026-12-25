use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        cost("{2}").and(SACRIFICE_THIS),
        effects::this_deals_damage_for_each_counter_on_it_to_first_target::<{ CounterKind::Charge as usize }>,
        "{2}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::HELIOPHIAL
};
