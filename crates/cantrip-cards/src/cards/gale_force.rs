use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Gale Force deals 5 damage to each creature with flying." (CR 120.2, 608.2c): every flier on the battlefield as the spell resolves.
pub static CARD: CardDef = CardDef { spell: spell(&[], |g, item| effects::damage_each_creature_with_flying(g, item, 5)), ..oracle::GALE_FORCE };
