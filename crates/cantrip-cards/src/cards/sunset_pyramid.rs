use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Brick as usize }, 3>),
    abilities: &[
        ability(cost("{2}, {T}").and(remove_counters(CounterKind::Brick, 1)), effects::draw_a_card, "{2}, {T}, Remove a brick counter from this artifact: Draw a card."),
        ability(cost("{2}, {T}"), effects::scry_one, "{2}, {T}: Scry 1."),
    ],
    ..oracle::SUNSET_PYRAMID
};
