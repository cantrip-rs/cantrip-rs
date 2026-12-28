use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Destroy target creature token." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::destroy_first_target, "{T}: Destroy target creature token.").targets(&[targets::CREATURE_TOKEN])],
    ..oracle::DOGGED_HUNTER
};
