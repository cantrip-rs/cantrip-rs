use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle deals combat damage to a player or planeswalker, draw a card" (CR 510.2, 121.1). Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER,
            effects::draw_a_card,
            "Whenever this Vehicle deals combat damage to a player or planeswalker, draw a card.",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::SILENT_SUBMERSIBLE
};
