use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { statics: &[protection::from_monocolored("Protection from monocolored")], ..oracle::GUARDIAN_OF_THE_GUILDPACT };
