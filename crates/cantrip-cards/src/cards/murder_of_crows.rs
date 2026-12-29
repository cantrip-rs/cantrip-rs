use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature dies, you may draw a card. If you do, discard a card." (CR 700.4, 603.2): one trigger for each other
/// creature that dies, whoever controlled it, read from its last-known characteristics (CR 603.10a); the draw is optional, and
/// the discard follows only if the draw was made (`may_draw_then_discard`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_DIES,
        effects::may_draw_then_discard,
        "Whenever another creature dies, you may draw a card. If you do, discard a card.",
    )],
    ..oracle::MURDER_OF_CROWS
};
