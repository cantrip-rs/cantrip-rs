use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a land you control enters tapped" (CR 603.6a).
fn land_you_control_enters_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::entering_tapped_under_your_control(q, me, event, |q, id| q.chars(id).is(CardType::Land))
}

/// "Choose one" as the trigger goes on the stack (CR 603.3c, 700.2b), with the second mode's target (CR 603.3d).
static MODAL: ModalDef = modes(&[
    mode(effects::untap_the_subject, "Untap that land."),
    mode(effects::tap_targets, "Tap target nonland permanent an opponent controls.").targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when_asked(EventMask::ZONE_CHANGE, land_you_control_enters_tapped),
        &MODAL,
        "Whenever a land you control enters tapped, choose one \u{2014}\n\u{2022} Untap that land.\n\u{2022} Tap target nonland permanent an opponent controls.",
    )],
    ..oracle::TILLER_ENGINE
};
