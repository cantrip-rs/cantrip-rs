use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more creature cards leave your graveyard" (CR 603.2c, 603.10a): once for the cards that left together.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_creature_card_in_your_graveyard],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::creature_card_leaves_your_graveyard),
        effects::plus_one_counter_on_this,
        "Whenever one or more creature cards leave your graveyard, put a +1/+1 counter on Cyan.",
    )
    .once_per_batch()],
    ..oracle::CYAN_VENGEFUL_SAMURAI
};
