use cantrip_api::*;
use cantrip_mechanics::{kicker, regenerate};
use cantrip_oracle as oracle;

// "If this creature was kicked, it enters with a +1/+1 counter on it." (CR 702.33d, 614.1c): the kicker's count of payments.
// "{B}: Regenerate this creature." (CR 701.19a): the ability's source, if it remains the same permanent (CR 400.7).
pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    enters: Some(kicker::enters_with_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    ..oracle::URBORG_SKELETON
};
