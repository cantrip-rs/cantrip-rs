use cantrip_api::*;
use cantrip_mechanics::statics::{have_indestructible, plus_pt, your_commander_creatures};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): the ability part first, the +2/+2 over the same creatures.
    statics: &[
        static_ability(Layer::Ability, your_commander_creatures, have_indestructible, "Commander creatures you control have indestructible."),
        static_ability(Layer::PtModify, your_commander_creatures, plus_pt::<2, 2>, "Commander creatures you control get +2/+2.").continues(),
    ],
    ..oracle::BASTION_PROTECTOR
};
