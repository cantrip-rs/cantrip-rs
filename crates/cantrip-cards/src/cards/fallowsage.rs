use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes tapped, you may draw a card." (CR 603.2, 603.5, 121.1): an unanswered "may" counts as no.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_BECOMES_TAPPED, effects::may_draw_a_card, "Whenever this creature becomes tapped, you may draw a card.")],
    ..oracle::FALLOWSAGE
};
