use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, choose one —" (CR 700.2, 603.3c): the mode is chosen as the trigger goes on the stack. The first
/// opens an Attraction for its controller; the second destroys target Attraction, whoever controls it, and so is the only mode
/// with a target.
static MODES: ModalDef = modes(&[
    mode(attractions::open_an_attraction, "Open an Attraction. (Put the top card of your Attraction deck onto the battlefield.)"),
    mode(effects::destroy_first_target, "Destroy target Attraction. (It's put into its owner's junkyard.)")
        .targets(&[attractions::ATTRACTION]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODES,
        "When this creature enters, choose one — • Open an Attraction. (Put the top card of your Attraction deck onto the battlefield.) • Destroy target Attraction. (It's put into its owner's junkyard.)",
    )],
    ..oracle::DRACONIAN_GATE_BOT
};
