use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, your_other_creatures_with_plus_one_counters};
use cantrip_mechanics::unleash;
use cantrip_oracle as oracle;

/// "Each other creature you control with a +1/+1 counter on it has haste." (CR 702.10a, layer 6): the shared helper picks the
/// creatures. Unleash is the same as on Dead Reveler: the enter choice and "can't block" while the counter is there.
pub static CARD: CardDef = CardDef {
    enters: Some(unleash::enters),
    statics: &[
        unleash::CANT_BLOCK,
        static_ability(
            Layer::Ability,
            your_other_creatures_with_plus_one_counters,
            have_haste,
            "Each other creature you control with a +1/+1 counter on it has haste.",
        ),
    ],
    ..oracle::EXAVA_RAKDOS_BLOOD_WITCH
};
