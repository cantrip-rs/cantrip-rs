use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "{3}{G}: Put a +1/+1 counter on target creature." (CR 602.2, 122.1), which both faces print: any creature, an opponent's too.
const PUT_A_COUNTER: AbilityDef = ability(
    cost("{3}{G}"),
    effects::plus_one_counters_on_target::<1>,
    "{3}{G}: Put a +1/+1 counter on target creature.",
)
.targets(&[targets::CREATURE]);

/// The nightbound face, Untamed Pup: "Other Wolves and Werewolves you control have trample." (CR 613.1f, layer 6, 702.19). Its own
/// trample and nightbound are the core's.
pub static BACK: CardDef = CardDef {
    abilities: &[PUT_A_COUNTER],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_wolves_and_werewolves_you_control,
        statics::have_trample,
        "Other Wolves and Werewolves you control have trample.",
    )],
    ..oracle::UNTAMED_PUP
};

/// The daybound face, Hound Tamer; its trample and daybound are the core's.
pub static CARD: CardDef = CardDef {
    abilities: &[PUT_A_COUNTER],
    back: Some(&BACK),
    ..oracle::HOUND_TAMER
};
