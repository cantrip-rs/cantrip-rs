use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "This creature enters with two +1/+1 counters on it." (CR 614.1c) "Each creature you control with a +1/+1 counter on it has
/// menace." (CR 613.1f, 702.111)
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_menace,
        "Each creature you control with a +1/+1 counter on it has menace.",
    )],
    ..oracle::HAGRA_CONSTRICTOR
};
