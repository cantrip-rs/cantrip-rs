use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "Pay",
    "pay {cost} to destroy a creature?",
    "Target creature with toughness up to the number of Shrines you control",
    "Pay {cost}",
    "Don't pay",
);

/// "Target creature with toughness X or less, where X is the number of Shrines you control." (CR 115.1, 208.1, 608.2b): X is
/// counted as the target is chosen and again as the ability resolves.
fn creature_within_the_shrines(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let shrine = q.words(asker.source).subtype(Subtype::Shrine);
    let x = permanents_with_subtype_you_control(q, asker.controller, shrine) as i32;
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).toughness.is_some_and(|v| v <= x))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}"), &PAY),
        "At the beginning of your end step, you may pay {1}. When you do, destroy target creature with toughness X or less, where X is the number of Shrines you control.",
    )],
    delayed: &[delayed_trigger(effects::destroy_first_target, "When you do, destroy target creature with toughness X or less, where X is the number of Shrines you control.")
        .targets(&[target(creature_within_the_shrines)])],
    ..oracle::GO_SHINTAI_OF_HIDDEN_CRUELTY
};
