use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { player_keywords: &[statics::YOU_HAVE_HEXPROOF], ..oracle::AEGIS_OF_THE_GODS };
