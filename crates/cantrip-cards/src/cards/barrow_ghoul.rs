use cantrip_api::*;
use cantrip_mechanics::{graveyards, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            graveyards::sacrifice_this_unless_exile_top_creature_card,
            "At the beginning of your upkeep, sacrifice this creature unless you exile the top creature card of your graveyard.",
        ),
    ],
    // "The top creature card of your graveyard" (CR 404.2): its owner orders cards put there together (CR 404.3).
    reads_graveyard_order: true,
    ..oracle::BARROW_GHOUL
};
