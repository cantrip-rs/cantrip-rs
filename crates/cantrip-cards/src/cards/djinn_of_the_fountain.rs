use cantrip_api::*;
use cantrip_mechanics::triggers::INSTANT_OR_SORCERY_YOU_CAST;
use cantrip_mechanics::{delayed, effects};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, choose one —" (CR 603.2, 700.2). The three modes are Oracle's three bullets:
/// this creature gets +1/+1 until end of turn (CR 611.2a, 613.4c); exile this creature and return it to the battlefield at the
/// beginning of the next end step (CR 603.7, 701.13); or scry 1 (CR 701.22).
static MODAL: ModalDef = modes(&[
    mode(effects::this_gets::<1, 1>, "This creature gets +1/+1 until end of turn."),
    mode(
        delayed::exile_this_then_return_at_next_end_step_0,
        "Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.",
    ),
    mode(effects::scry_one, "Scry 1."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        &MODAL,
        "Whenever you cast an instant or sorcery spell, choose one \u{2014} This creature gets +1/+1 until end of turn; or exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step; or scry 1.",
    )],
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return it to the battlefield under its owner's control.")],
    ..oracle::DJINN_OF_THE_FOUNTAIN
};
