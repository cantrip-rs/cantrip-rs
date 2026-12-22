use cantrip_api::*;
use cantrip_mechanics::attach::attach_to_target;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 701.3b: it is attached only if the target is still a legal one as this resolves; nothing is otherwise.
        triggered(THIS_ENTERS, attach_to_target, "When this Equipment enters, attach it to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{4}"), "Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 1>, "Equipped creature gets +2/+1."),
    ],
    ..oracle::BRAMBLE_ARMOR
};
