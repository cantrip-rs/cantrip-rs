use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_this, "Put a +1/+1 counter on this creature."),
    mode(effects::return_first_target_to_hand, "Return target creature to its owner's hand.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014} Put a +1/+1 counter on this creature; or return target creature to its owner's hand.",
    )],
    ..oracle::AVEN_SURVEYOR
};
