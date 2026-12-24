use cantrip_api::*;
use cantrip_mechanics::cloak::cloak_top_of_library;
use cantrip_mechanics::{effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Cloak the top card of your library" (CR 701.58a): the controller's top card is turned face down onto the battlefield
/// as a 2/2 with ward 2, and nothing is cloaked from an empty library.
fn cloak_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cloak_top_of_library(g, item.controller, item.controller)?;
    Ok(())
}

/// "Choose one" (CR 700.2): the mode is chosen as the ability is activated. Goad needs a creature target; the other two do not. Drawing one card (CR 121.1) is the third mode.
static MODAL: ModalDef = modes(&[
    mode(cloak_top_card, "Cloak the top card of your library."),
    mode(goad::goad_first_target, "Goad target creature.").targets(&[targets::CREATURE]),
    mode(|g, item| effects::draw(g, item, 1), "Draw a card."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::surveil(g, item, 1), "When this artifact enters, surveil 1."),
        modal_ability(
            cost("{2}").and(SACRIFICE_THIS),
            &MODAL,
            "{2}, Sacrifice this artifact: Choose one \u{2014} \u{2022} Cloak the top card of your library. \u{2022} Goad target creature. \u{2022} Draw a card.",
        ),
    ],
    ..oracle::RANSOM_NOTE
};
