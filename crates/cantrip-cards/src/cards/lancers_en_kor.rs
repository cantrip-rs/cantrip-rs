use cantrip_api::*;
use cantrip_mechanics::redirection;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[redirection::EN_KOR],
    granted_replacements: &[redirection::EN_KOR_REDIRECTION],
    ..oracle::LANCERS_EN_KOR
};
