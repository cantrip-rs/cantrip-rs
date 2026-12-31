use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Choose up to one" as the trigger goes on the stack (CR 603.3c, 700.2b): with none chosen it is removed from the
/// stack; a chosen mode brings its target (CR 603.3d).
static MODAL: ModalDef = modes(&[
    mode(effects::tap_targets, "Tap target creature.").targets(&[targets::CREATURE]),
    mode(effects::target_doesnt_untap_during_its_controllers_next_untap_step, "Target creature doesn't untap during its controller's next untap step.")
        .targets(&[targets::CREATURE]),
])
.choose(0, 1);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        &MODAL,
        "At the beginning of combat on your turn, choose up to one \u{2014}\n\u{2022} Tap target creature.\n\u{2022} Target creature doesn't untap during its controller's next untap step.",
    )],
    ..oracle::DREAMSHACKLE_GEIST
};
