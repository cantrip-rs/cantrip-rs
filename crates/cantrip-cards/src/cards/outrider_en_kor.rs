use cantrip_api::*;
use cantrip_mechanics::{flanking, redirection};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[flanking::TRIGGER, redirection::EN_KOR],
    granted_replacements: &[redirection::EN_KOR_REDIRECTION],
    ..oracle::OUTRIDER_EN_KOR
};
