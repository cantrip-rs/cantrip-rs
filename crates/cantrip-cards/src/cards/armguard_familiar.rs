use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::reconfigure;
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        reconfigure::attach(mana("{4}"), "Reconfigure {4} ({4}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{4}"), "Reconfigure {4} ({4}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    // The ward the equipped creature has is that creature's own ability (CR 702.21a, 613.1f), beside the Familiar's.
    delayed: &[ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1."),
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Equipped creature has ward {2}."),
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
    ],
    reconfigure: true,
    ..oracle::ARMGUARD_FAMILIAR
};
