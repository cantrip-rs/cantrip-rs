use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

const TEXT: &str = "As long as you control a token, this creature gets +2/+0.";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, |g, item| tokens::investigate(g, item.controller), "When this creature enters, investigate.")],
    statics: &[static_ability(Layer::PtModify, statics::itself_while_you_control_a_token, statics::plus_pt::<2, 0>, TEXT)],
    ..oracle::BRIARBRIDGE_TRACKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
