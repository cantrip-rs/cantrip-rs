use cantrip_api::*;
use cantrip_mechanics::statics::have_trample;
use cantrip_mechanics::unleash;
use cantrip_oracle as oracle;

/// "This creature has trample as long as it has a +1/+1 counter on it." (CR 702.19, 613.1f): the same condition as Chaos Imps' trample
/// line, read on the source only while it has a +1/+1 counter, whatever put it there.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        unleash::itself_with_a_plus_counter,
        have_trample,
        "This creature has trample as long as it has a +1/+1 counter on it.",
    )],
    ..oracle::BALOTH_PUP
};
