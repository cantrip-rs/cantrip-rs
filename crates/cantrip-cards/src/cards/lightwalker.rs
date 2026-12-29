use cantrip_api::*;
use cantrip_mechanics::statics::have_flying;
use cantrip_mechanics::unleash;
use cantrip_oracle as oracle;

/// "This creature has flying as long as it has a +1/+1 counter on it." (CR 702.9, 613.1f): the source only, and only while it has a
/// +1/+1 counter, whatever put it there (the same condition as Baloth Pup's trample line).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        unleash::itself_with_a_plus_counter,
        have_flying,
        "This creature has flying as long as it has a +1/+1 counter on it.",
    )],
    ..oracle::LIGHTWALKER
};
