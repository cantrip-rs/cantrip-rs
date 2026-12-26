use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, destroy target nonblack creature. It can't be regenerated." (CR 701.8, 701.19c): the
/// destruction goes through a regeneration shield made in response.
pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(THIS_ENTERS, effects::destroy_first_target_no_regen, "When this creature enters, destroy target nonblack creature. It can't be regenerated.")
            .targets(&[targets::NONBLACK_CREATURE]),
    ],
    ..oracle::DARK_HATCHLING
};
