use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Needle Storm deals 4 damage to each creature with flying" (CR 120.3). The spell has no targets, so it always resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::damage_each_creature_with_flying(g, item, 4)),
    ..oracle::NEEDLE_STORM
};
