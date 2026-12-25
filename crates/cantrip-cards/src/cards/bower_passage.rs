use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { block_rules: &[combat::flyers_cant_block_creatures_you_control], ..oracle::BOWER_PASSAGE };
