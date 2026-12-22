use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::reconfigure;
use cantrip_mechanics::statics::have_double_strike;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Double strike",
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_double_strike, "Equipped creature has double strike."),
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
    ],
    abilities: &[
        reconfigure::attach(mana("{2}"), "Reconfigure {2} ({2}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{2}"), "Reconfigure {2} ({2}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    reconfigure: true,
    ..oracle::LIZARD_BLADES
};
