use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each instant and sorcery card in your graveyard" (CR 601.2f, 118.7a). "You have no
/// maximum hand size" (CR 402.2): a static ability that removes the cleanup discard (CR 514.1).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_instant_and_sorcery_in_your_graveyard],
    play_rules: &[PlayRule::MaximumHandSize(None)],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::put_a_counter_on_this_then_draw_for_each::<{ CounterKind::Knowledge as usize }>,
        "At the beginning of your upkeep, put a knowledge counter on The Magic Mirror, then draw a card for each knowledge counter on The Magic Mirror.",
    )],
    ..oracle::THE_MAGIC_MIRROR
};
