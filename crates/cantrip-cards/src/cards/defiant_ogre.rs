use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, choose one" (CR 700.2b): the mode is chosen as the ability is put on the stack. The first mode
/// puts a +1/+1 counter on this creature; the second destroys target artifact (CR 701.8a).
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_this, "Put a +1/+1 counter on this creature."),
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on this creature.\n\u{2022} Destroy target artifact.",
    )],
    ..oracle::DEFIANT_OGRE
};
