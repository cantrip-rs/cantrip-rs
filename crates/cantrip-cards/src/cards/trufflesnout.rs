use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Choose one as it enters (CR 603.3c, 700.2b): put a +1/+1 counter on this creature, or you gain 4 life.
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_this, "Put a +1/+1 counter on this creature."),
    mode(effects::gain_life_amount::<4>, "You gain 4 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(THIS_ENTERS, &MODAL, "When this creature enters, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on this creature.\n\u{2022} You gain 4 life.")],
    ..oracle::TRUFFLESNOUT
};
