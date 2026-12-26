use cantrip_api::*;
use cantrip_mechanics::{kicker, statics};
use cantrip_oracle as oracle;

/// "Each creature you control with a +1/+1 counter on it has trample" (CR 613.1f, 702.19), itself included once it has one.
pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{G}")),
    enters: Some(kicker::enters_with_plus_one_counters_if_kicked::<2>),
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_trample,
        "Each creature you control with a +1/+1 counter on it has trample.",
    )],
    ..oracle::GNARLID_COLONY
};
