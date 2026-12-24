use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy X target artifacts." (CR 107.3, 115.1, 601.2b): X is announced as the spell is cast, and X targets are chosen with
/// it. Each still legal as it resolves is destroyed together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT.counted()], effects::destroy_each_target),
    ..oracle::BY_FORCE
};
