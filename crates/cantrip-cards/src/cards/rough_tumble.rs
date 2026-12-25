use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Rough: "Rough deals 2 damage to each creature without flying." (CR 120.3, 702.9): one damage event, a creature without flying.
pub static ROUGH: CardDef = CardDef { spell: spell(&[], effects::damage_each_creature_without_flying::<2>), ..oracle::ROUGH };

/// Tumble: "Tumble deals 6 damage to each creature with flying." (CR 120.3, 702.9).
pub static TUMBLE: CardDef = CardDef { spell: spell(&[], |g, item| effects::damage_each_creature_with_flying(g, item, 6)), ..oracle::TUMBLE };

pub static CARD: CardDef = CardDef { split: Some((&ROUGH, &TUMBLE)), ..oracle::ROUGH_TUMBLE };

pub static EXTRA: &[&CardDef] = &[&ROUGH, &TUMBLE];
