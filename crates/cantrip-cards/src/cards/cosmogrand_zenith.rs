use cantrip_api::*;
use cantrip_mechanics::{flurry, tokens};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(tokens::create_human_soldiers::<2>, "Create two 1/1 white Human Soldier creature tokens."),
    mode(effects::plus_one_counter_on_each_creature_you_control, "Put a +1/+1 counter on each creature you control."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[flurry::modal_trigger(&MODAL, "Whenever you cast your second spell each turn, choose one \u{2014} Create two 1/1 white Human Soldier creature tokens.; or Put a +1/+1 counter on each creature you control.")],
    ..oracle::COSMOGRAND_ZENITH
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
