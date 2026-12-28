use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Look at target opponent's hand. Draw a card." (CR 701.20e, 121.1): only the caster sees the hand.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], hand::look_at_target_players_hand_then_draw_a_card), ..oracle::SORCEROUS_SIGHT };
