use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target attacking creature. Draw a card." (CR 115.1, 121.1, 508.1k, 701.8).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], effects::destroy_first_target_and_draw_a_card),
    ..oracle::BRIGHT_REPRISAL
};
