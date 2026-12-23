use cantrip_api::*;
use cantrip_mechanics::{lore, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], |g, item| lore::target_opponent_chooses_a_card_to_return(g, item, cost("{G}"))),
    ..oracle::FORGOTTEN_LORE
};
