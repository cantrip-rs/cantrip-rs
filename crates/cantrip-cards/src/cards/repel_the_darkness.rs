use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Draw a card." (CR 115.6, 701.26a, 121.1): none, one or two, those still legal tapped together; cast with
/// no target at all it still draws.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], effects::tap_targets_then_draw_a_card), ..oracle::REPEL_THE_DARKNESS };
