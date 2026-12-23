use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Counter target spell unless its controller pays {1}." (CR 602.2, 701.6a, 118.12): the tap is the cost. The spell's
/// controller is asked to pay {1} as the spell is countered, and it is countered if they do not (`counter_first_target_unless_pays`).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::counter_first_target_unless_pays::<1>, "{T}: Counter target spell unless its controller pays {1}.")
        .targets(&[targets::SPELL])],
    ..oracle::DISRUPTIVE_STUDENT
};
