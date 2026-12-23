use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Charge as usize }, 3>),
    abilities: &[
        ability(cost("{U}{U}, {T}"), effects::charge_counters_on_self::<1>, "{U}{U}, {T}: Put a charge counter on this artifact."),
        ability(cost("{2}, {T}").and(remove_counters(CounterKind::Charge, 1)), |g, item| effects::draw(g, item, 1), "{2}, {T}, Remove a charge counter from this artifact: Draw a card."),
    ],
    ..oracle::TRIGON_OF_THOUGHT
};
