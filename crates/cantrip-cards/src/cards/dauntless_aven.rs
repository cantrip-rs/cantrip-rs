use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, untap target creature you control." (CR 701.26b, 115.1): a creature you control, the attacker
/// included; an opponent's creature is refused.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, effects::untap_targets, "Whenever this creature attacks, untap target creature you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::DAUNTLESS_AVEN
};
