use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::reconfigure;
use cantrip_mechanics::statics::{have_reach, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        reconfigure::attach(mana("{4}"), "Reconfigure {4} ({4}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{4}"), "Reconfigure {4} ({4}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 4>, "Equipped creature gets +1/+4."),
        static_ability(Layer::Ability, attached_object, have_reach, "Equipped creature has reach."),
    ],
    reconfigure: true,
    ..oracle::WEBSPINNER_CUFF
};
