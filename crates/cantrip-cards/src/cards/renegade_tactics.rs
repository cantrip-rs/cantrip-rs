use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature can't block this turn. Draw a card." (CR 509.1b, 121.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::first_target_cant_block_this_turn_then_draw_a_card),
    ..oracle::RENEGADE_TACTICS
};
