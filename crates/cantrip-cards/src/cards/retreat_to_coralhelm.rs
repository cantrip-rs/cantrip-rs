use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "You may tap or untap target creature." (CR 701.26a, 115.1): the choice of tap or untap is made as this resolves.
fn may_tap_or_untap_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, this)
}

static MODAL: ModalDef = modes(&[
    mode(may_tap_or_untap_target_creature, "You may tap or untap target creature.").targets(&[targets::CREATURE]),
    mode(effects::scry_one, "Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
]);

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[modal_triggered(
        LANDFALL,
        &MODAL,
        "Landfall \u{2014} Whenever a land you control enters, choose one \u{2014}\n\u{2022} You may tap or untap target creature.\n\u{2022} Scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
    )],
    ..oracle::RETREAT_TO_CORALHELM
};
