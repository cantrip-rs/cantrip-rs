use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, untap up to one other target creature." (CR 115.1, 701.26b): none chosen is allowed; the
/// target is another creature, never this one, and may be an opponent's.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, effects::untap_targets, "Whenever this creature attacks, untap up to one other target creature.")
        .targets(&[targets::OTHER_CREATURE.between(0, 1)])],
    ..oracle::TRICERATON_REGENTA
};
