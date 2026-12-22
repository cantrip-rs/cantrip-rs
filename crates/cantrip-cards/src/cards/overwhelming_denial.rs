use cantrip_api::*;
use cantrip_mechanics::{effects, surge, targets};
use cantrip_oracle as oracle;

/// "Surge {U}{U}" (CR 702.117a): cast for {U}{U} if you have cast another spell this turn. "This spell can't be countered."
/// (CR 101.2) and "Counter target spell." (CR 701.6a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ways: &[surge::way(mana("{U}{U}"), "Surge {U}{U}")],
    ..oracle::OVERWHELMING_DENIAL
};
