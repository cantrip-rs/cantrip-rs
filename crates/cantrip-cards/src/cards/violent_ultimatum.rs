use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy three target permanents." (CR 115.1, 701.8a): exactly three targets are chosen as the spell is cast, so it can't be
/// cast with fewer. Each of them still legal as it resolves is destroyed together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT.between(3, 3)], effects::destroy_each_target),
    ..oracle::VIOLENT_ULTIMATUM
};
