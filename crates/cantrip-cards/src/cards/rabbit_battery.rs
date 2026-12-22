use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::reconfigure;
use cantrip_mechanics::statics::{have_haste, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        reconfigure::attach(mana("{R}"), "Reconfigure {R} ({R}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{R}"), "Reconfigure {R} ({R}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
        static_ability(Layer::Ability, attached_object, have_haste, "Equipped creature has haste."),
    ],
    reconfigure: true,
    ..oracle::RABBIT_BATTERY
};
