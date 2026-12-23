use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Page as usize }>,
            "At the beginning of your upkeep, you may put a page counter on this artifact.",
        ),
        ability(cost("{4}, {T}").and(SACRIFICE_THIS), effects::draw_for_each_counter_on_this::<{ CounterKind::Page as usize }>, "{4}, {T}, Sacrifice this artifact: Draw X cards, where X is the number of page counters on this artifact."),
    ],
    ..oracle::BARRINS_CODEX
};
