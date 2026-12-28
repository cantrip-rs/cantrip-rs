use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target attacking creature. Draw a card." (CR 406.2, 508.1k, 121.1): a creature that has left combat by then is an illegal target.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::ATTACKING_CREATURE], effects::exile_first_target_then_draw_a_card), ..oracle::SECOND_THOUGHTS };
