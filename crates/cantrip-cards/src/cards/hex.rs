use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy six target creatures." (CR 115.1, 701.8a): exactly six targets are chosen as the spell is cast, so it can't be cast
/// with fewer. Each of them still legal as it resolves is destroyed together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(6, 6)], effects::destroy_each_target),
    ..oracle::HEX
};
