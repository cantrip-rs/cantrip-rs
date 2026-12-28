use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

const TEXT: &str = "As long as you control a token, this creature gets +2/+0 and has trample.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::itself_while_you_control_a_token, statics::have_trample, TEXT),
        static_ability(Layer::PtModify, statics::itself_while_you_control_a_token, statics::plus_pt::<2, 0>, TEXT),
    ],
    ..oracle::DRUID_OF_THE_SPADE
};
