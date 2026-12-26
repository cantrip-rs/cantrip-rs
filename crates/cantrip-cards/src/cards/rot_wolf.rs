use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dealt damage by Rot Wolf this turn dies, you may draw a card" (CR 603.2, 121.1). The creature that died is
/// the trigger's subject only through the event; the draw is the controller's choice, asked when the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
        effects::may_draw_a_card,
        "Whenever a creature dealt damage by Rot Wolf this turn dies, you may draw a card.",
    )],
    ..oracle::ROT_WOLF
};
