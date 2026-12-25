use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Bloomwielder Dryads: "Ward {2}. At the beginning of your end step, put a +1/+1 counter on target creature you control."
/// (CR 702.21a, 513.1 end step, 603.2)
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            triggers::YOUR_END_STEP,
            effects::plus_one_counter_on_target,
            "At the beginning of your end step, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::BLOOMWIELDER_DRYADS
};

/// "When this Siege enters, put a +1/+1 counter on each creature you control." (CR 122.1a)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_each_creature_you_control,
        "When this Siege enters, put a +1/+1 counter on each creature you control.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_MOAG
};
