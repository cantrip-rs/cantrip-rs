use cantrip_api::*;
use cantrip_mechanics::players::opponents_cant_make_you_sacrifice;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { cause_rules: &[opponents_cant_make_you_sacrifice], ..oracle::SIGARDA_HOST_OF_HERONS };
