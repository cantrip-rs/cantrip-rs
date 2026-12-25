use cantrip_api::*;
use cantrip_mechanics::{graveyards, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // A static ability that lets you take a special action (CR 116.2): it uses no stack, and the discard is all it does.
        ability(DISCARD_THIS, |_, _| Ok(()), "You may discard this card any time you could cast an instant.").from(ZoneKind::Hand).special_action(),
        triggered(
            triggers::YOUR_UPKEEP,
            graveyards::sacrifice_this_unless_exile_top_creature_card,
            "At the beginning of your upkeep, sacrifice this creature unless you exile the top creature card of your graveyard.",
        ),
    ],
    // "The top creature card of your graveyard" (CR 404.2): its owner orders cards put there together (CR 404.3).
    reads_graveyard_order: true,
    ..oracle::CIRCLING_VULTURES
};
