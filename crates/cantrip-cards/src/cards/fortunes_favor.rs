use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_opponent_separates_top_n_you_keep_a_pile::<4>),
    ..oracle::FORTUNES_FAVOR
};
