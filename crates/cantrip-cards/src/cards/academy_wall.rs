use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, you may draw a card. If you do, discard a card. This ability triggers only once
/// each turn." (CR 603.2, 121.1, 701.9): an optional draw then discard on each of your instant or sorcery casts, capped at one
/// trigger per turn, so the second spell of a turn does not trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::INSTANT_OR_SORCERY_YOU_CAST, effects::may_draw_then_discard, "Whenever you cast an instant or sorcery spell, you may draw a card. If you do, discard a card. This ability triggers only once each turn.")
        .triggers_each_turn(1)],
    ..oracle::ACADEMY_WALL
};
