use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], hand::target_opponent_discards_chosen_nonland), ..oracle::PILFER };
