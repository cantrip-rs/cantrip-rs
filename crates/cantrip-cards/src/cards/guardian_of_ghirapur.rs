use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, exile up to one other target creature or artifact you control. Return it to the battlefield under
/// its owner's control at the beginning of the next end step." (CR 603.7, 400.7)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        delayed::exile_target_then_return_at_next_end_step_0,
        "When this creature enters, exile up to one other target creature or artifact you control. Return it to the battlefield under its owner's control at the beginning of the next end step.",
    )
    .targets(&[targets::ANOTHER_ARTIFACT_OR_CREATURE_YOU_CONTROL.optional()])],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "Return it to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    ..oracle::GUARDIAN_OF_GHIRAPUR
};
