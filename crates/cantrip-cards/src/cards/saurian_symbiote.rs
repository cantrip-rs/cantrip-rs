use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_this, "Put a +1/+1 counter on this creature."),
    mode(tokens::create_a_saproling, "Create a 1/1 green Saproling creature token."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on this creature.\n\u{2022} Create a 1/1 green Saproling creature token.",
    )],
    ..oracle::SAURIAN_SYMBIOTE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
