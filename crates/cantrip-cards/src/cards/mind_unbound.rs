use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::put_a_counter_on_this_then_draw_for_each::<{ CounterKind::Lore as usize }>,
        "At the beginning of your upkeep, put a lore counter on this enchantment, then draw a card for each lore counter on this enchantment.",
    )],
    ..oracle::MIND_UNBOUND
};
