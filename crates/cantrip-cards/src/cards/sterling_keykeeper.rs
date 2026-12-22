use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), effects::tap_targets, "{2}, {T}: Tap target non-Mount creature.").targets(&[target(targets::creature_not_of_subtype::<{ lands::sub(Subtype::Mount) }>)])],
    ..oracle::STERLING_KEYKEEPER
};
