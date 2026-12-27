use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Corrosive Gale deals X damage to each creature with flying." (CR 107.3a, 120.3). The {G/P} cost is paid with {G} or 2 life
/// (CR 107.4f), as the printed cost gives.
pub static CARD: CardDef = CardDef { spell: spell(&[], |g, item| effects::damage_each_creature_with_flying(g, item, item.x)), ..oracle::CORROSIVE_GALE };
