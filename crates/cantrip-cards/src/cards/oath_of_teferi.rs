use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, triggers};
use cantrip_oracle as oracle;

/// "Planeswalkers you control" (CR 109.4, 606.3).
fn planeswalkers_you_control(q: &dyn Query, asker: &Asker, permanent: ObjectId) -> bool {
    q.controller(permanent) == asker.controller && q.chars(permanent).is(CardType::Planeswalker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        delayed::exile_target_then_return_at_next_end_step_0,
        "When Oath of Teferi enters, exile another target permanent you control. Return it to the battlefield under its owner's control at the beginning of the next end step.",
    )
    .targets(&[targets::ANOTHER_PERMANENT_YOU_CONTROL])],
    delayed: &[delayed_trigger(delayed::return_subject_to_battlefield, "Return it to the battlefield under its owner's control at the beginning of the next end step.")],
    // "You may activate the loyalty abilities of planeswalkers you control twice each turn rather than only once." (CR 606.3):
    // twice, however many of these say so (the ruling).
    activation_allowances: &[ActivationAllowance { abilities: LimitedAbilities::Loyalty, times: ActivationTimes::RatherThanOnce(2), applies: planeswalkers_you_control }],
    ..oracle::OATH_OF_TEFERI
};
