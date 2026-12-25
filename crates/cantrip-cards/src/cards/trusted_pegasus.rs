use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, effects::first_target_gains_flying, "Whenever this creature attacks, target attacking creature without flying gains flying until end of turn.")
        .targets(&[targets::ATTACKING_CREATURE_WITHOUT_FLYING])],
    ..oracle::TRUSTED_PEGASUS
};
