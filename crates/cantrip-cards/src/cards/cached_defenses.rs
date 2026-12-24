use cantrip_api::*;
use cantrip_mechanics::bolster;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], bolster::effect::<3>),
    ..oracle::CACHED_DEFENSES
};
