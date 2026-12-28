use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap target creature. Draw a card." (CR 701.26a, 121.1): a creature that is already tapped is still a legal target, and the card is
/// drawn all the same.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::tap_targets_then_draw_a_card), ..oracle::PRESSURE_POINT };
