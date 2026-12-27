use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, ingest, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, you may draw a card. If you do, discard a card" (CR 603.6c, 121.3, 701.9): the shared loot, the
/// draw and the discard as one choice (`may_draw_then_discard`).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        ingest::TRIGGER,
        triggered(
            triggers::THIS_DIES,
            effects::may_draw_then_discard,
            "When this creature dies, you may draw a card. If you do, discard a card.",
        ),
    ],
    ..oracle::SALVAGE_DRONE
};
