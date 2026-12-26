use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Oxidize: "Destroy target artifact. It can't be regenerated." (CR 701.8, 701.19c): a regeneration shield made in response
/// does not save it.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target_no_regen),
    ..oracle::OXIDIZE
};
