use cantrip_api::*;
use cantrip_mechanics::{reconfigure, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_OR_EQUIPPED_CREATURE_ATTACKS,
            triggers::subject_gets::<2, 0>,
            "Whenever this creature or equipped creature attacks, it gets +2/+0 until end of turn.",
        ),
        reconfigure::attach(mana("{2}"), "Reconfigure {2} ({2}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{2}"), "Reconfigure {2} ({2}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[reconfigure::NOT_A_CREATURE_WHILE_ATTACHED],
    reconfigure: true,
    ..oracle::CHAINFLAIL_CENTIPEDE
};
