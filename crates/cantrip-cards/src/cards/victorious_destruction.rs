use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or land. Its controller loses 1 life." (CR 701.8a, 119.3, 608.2b, 608.2h)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_LAND], effects::destroy_first_target_and_its_controller_loses::<1>),
    ..oracle::VICTORIOUS_DESTRUCTION
};
