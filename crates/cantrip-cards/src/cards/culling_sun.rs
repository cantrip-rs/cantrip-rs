use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy each creature with mana value 3 or less." Every such creature goes at once, whoever controls it (CR 701.8a,
/// 202.3); a creature with a regeneration shield is saved by the shield, and nothing else on the battlefield is affected.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_creatures_with_mana_value_at_most::<3>),
    ..oracle::CULLING_SUN
};
