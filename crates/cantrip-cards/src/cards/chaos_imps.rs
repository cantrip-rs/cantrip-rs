use cantrip_api::*;
use cantrip_mechanics::statics::have_trample;
use cantrip_mechanics::unleash;
use cantrip_oracle as oracle;

/// "This creature has trample as long as it has a +1/+1 counter on it." (CR 702.19, 613.1f): the source only, and only while it has
/// a +1/+1 counter, whatever put it there. Unleash's "can't block" line uses the same condition.
pub static CARD: CardDef = CardDef {
    enters: Some(unleash::enters),
    statics: &[
        unleash::CANT_BLOCK,
        static_ability(
            Layer::Ability,
            unleash::itself_with_a_plus_counter,
            have_trample,
            "This creature has trample as long as it has a +1/+1 counter on it.",
        ),
    ],
    ..oracle::CHAOS_IMPS
};
