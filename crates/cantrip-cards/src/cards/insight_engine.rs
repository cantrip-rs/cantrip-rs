use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), effects::put_a_counter_on_this_then_draw_for_each::<{ CounterKind::Charge as usize }>, "{2}, {T}: Put a charge counter on this artifact, then draw a card for each charge counter on it.")],
    ..oracle::INSIGHT_ENGINE
};
