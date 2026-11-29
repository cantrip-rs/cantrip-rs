use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a creature: Scry 1." The sacrifice is the activation's cost (CR 602.2b, 701.21a), so the creature is gone
/// before the ability can be responded to; Viscera Seer may sacrifice itself. Scry 1 is the keyword action (CR 701.22a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(sacrifice(1, targets::filters::creature), |g, item| effects::scry(g, item, 1), "Sacrifice a creature: Scry 1.")],
    ..oracle::VISCERA_SEER
};
