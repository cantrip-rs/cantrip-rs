use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, target creature gets -2/-2 until end of turn." (CR 603.10a, 608.2b, 611.2a): the target is required, and
/// nothing happens if it is no longer a legal target as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::target_creature_gets::<-2, -2>, "When this creature dies, target creature gets -2/-2 until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::DISEASE_CARRIERS
};
