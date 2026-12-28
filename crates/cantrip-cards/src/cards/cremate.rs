use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target card from a graveyard. Draw a card." (CR 406.2, 121.1): a card in any player's graveyard.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CARD_IN_A_GRAVEYARD], effects::exile_first_target_then_draw_a_card), ..oracle::CREMATE };
