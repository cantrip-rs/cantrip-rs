use cantrip_api::*;
use cantrip_mechanics::snow::another_snow_permanent_you_control;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, if you control another snow permanent, exile target permanent other than this creature. Return that
/// card to the battlefield under its owner's control at the beginning of the next end step" (CR 603.4, 603.7, 205.4g). The "if" is an
/// intervening if, asked as the trigger goes on the stack and again as it resolves; the target is any other permanent, whoever
/// controls it, and the exiled card returns under its owner's control (`delayed::exile_target_then_return_at_next_end_step_0`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        delayed::exile_target_then_return_at_next_end_step_0,
        "When this creature enters, if you control another snow permanent, exile target permanent other than this creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.",
    )
    .condition(another_snow_permanent_you_control)
    .targets(&[targets::OTHER_PERMANENT])],
    delayed: &[delayed_trigger(delayed::return_subject_to_battlefield, "Return that card to the battlefield under its owner's control at the beginning of the next end step.")],
    ..oracle::BLIZZARD_STRIX
};
