use cantrip_api::*;
use cantrip_mechanics::replacements::DAMAGE_LEAVES_YOU_AT_1_WHILE_YOU_CONTROL_A_CREATURE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { replacements: &[DAMAGE_LEAVES_YOU_AT_1_WHILE_YOU_CONTROL_A_CREATURE], ..oracle::WORSHIP };
