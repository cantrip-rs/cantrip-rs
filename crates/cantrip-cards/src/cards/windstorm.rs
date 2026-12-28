use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Windstorm deals X damage to each creature with flying" (CR 120.3): X is the value announced as the spell is cast (CR 601.2b).
/// The spell has no targets, so it always resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::damage_each_creature_with_flying(g, item, item.x)),
    ..oracle::WINDSTORM
};
