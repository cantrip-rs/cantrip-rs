use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards a card. Draw a card." (CR 701.9b, 121.1): the player may be Unhinge's own controller.
pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::PLAYER], effects::target_player_discards_a_card_then_draw_a_card), ..oracle::UNHINGE };
