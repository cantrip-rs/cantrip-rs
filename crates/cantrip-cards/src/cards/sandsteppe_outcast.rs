use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_this, "Put a +1/+1 counter on this creature."),
    mode(tokens::create_a_white_flying_spirit, "Create a 1/1 white Spirit creature token with flying."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on this creature.\n\u{2022} Create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::SANDSTEPPE_OUTCAST
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
