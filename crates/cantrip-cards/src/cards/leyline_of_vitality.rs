use cantrip_api::*;
use cantrip_mechanics::effects::may_gain_1_life;
use cantrip_mechanics::statics::{self, plus_pt, your_creatures};
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ENTERS;
use cantrip_oracle as oracle;

/// "If this card is in your opening hand, you may begin the game with it on the battlefield" (CR 103.6), "Creatures you control get
/// +0/+1" (CR 613.4c), and "Whenever a creature you control enters, you may gain 1 life."
pub static CARD: CardDef = CardDef {
    opening_hand: Some(statics::BEGIN_ON_THE_BATTLEFIELD),
    statics: &[static_ability(Layer::PtModify, your_creatures, plus_pt::<0, 1>, "Creatures you control get +0/+1.")],
    abilities: &[triggered(CREATURE_YOU_CONTROL_ENTERS, may_gain_1_life, "Whenever a creature you control enters, you may gain 1 life.")],
    ..oracle::LEYLINE_OF_VITALITY
};
