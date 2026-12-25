use cantrip_api::*;
use cantrip_mechanics::{exchange, select, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT.between(2, 2).together(select::SHARE_A_PERMANENT_TYPE)], exchange::control_of_two_targets),
    ..oracle::ROLE_REVERSAL
};
