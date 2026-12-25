use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}, {T}").and(sacrifice(1, targets::filters::land)), effects::draw_a_card_then_put_a_counter_on_this::<{ CounterKind::Charge as usize }>, "{2}, {T}, Sacrifice a land: Draw a card and put a charge counter on this artifact."),
        ability(remove_counters(CounterKind::Charge, 3), |g, item| effects::draw(g, item, 1), "Remove three charge counters from this artifact: Draw a card."),
    ],
    ..oracle::ARCANE_SPYGLASS
};
