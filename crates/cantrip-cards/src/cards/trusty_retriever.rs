use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, choose one — • Put a +1/+1 counter on this creature. • Return target artifact or enchantment card
/// from your graveyard to your hand." (CR 700.2, 603.3c): the mode is chosen as the trigger is put on the stack; the second one
/// can't be chosen without a card to target.
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_this, "Put a +1/+1 counter on this creature."),
    mode(effects::return_first_target_to_hand, "Return target artifact or enchantment card from your graveyard to your hand.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014} Put a +1/+1 counter on this creature; or return target artifact or enchantment card from your graveyard to your hand.",
    )],
    ..oracle::TRUSTY_RETRIEVER
};
