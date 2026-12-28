use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Squall deals 2 damage to each creature with flying." (CR 120.3): one damage event for every creature with flying on the
/// battlefield as the spell resolves, all dealt together (CR 120.2).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::damage_each_creature_with_flying(g, item, 2)),
    ..oracle::SQUALL
};
