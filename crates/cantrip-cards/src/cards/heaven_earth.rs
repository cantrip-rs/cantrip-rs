use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Heaven deals X damage to each creature with flying." (CR 107.3a, 120.3).
pub static HEAVEN: CardDef = CardDef { spell: spell(&[], |g, item| effects::damage_each_creature_with_flying(g, item, item.x)), ..oracle::HEAVEN };

/// "Earth deals X damage to each creature without flying." (CR 107.3a, 120.3).
pub static EARTH: CardDef = CardDef { spell: spell(&[], |g, item| effects::damage_each_creature_without_flying_n(g, item, item.x)), ..oracle::EARTH };

pub static CARD: CardDef = CardDef { split: Some((&HEAVEN, &EARTH)), ..oracle::HEAVEN_EARTH };
pub static EXTRA: &[&CardDef] = &[&HEAVEN, &EARTH];
