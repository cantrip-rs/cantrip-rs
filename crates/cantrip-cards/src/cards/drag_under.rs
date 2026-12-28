use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Draw a card." (CR 400.3, 121.1)
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand_then_draw_a_card), ..oracle::DRAG_UNDER };
