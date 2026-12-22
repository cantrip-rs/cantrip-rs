use cantrip_api::*;
use cantrip_mechanics::attach::attach_to_target;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::attached_object_during_your_turn;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics::have_flying;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 701.3b: it is attached only if the target is still a legal one as this resolves; nothing is otherwise.
        triggered(THIS_ENTERS, attach_to_target, "When this Equipment enters, attach it to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{2}"), "Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0."),
        static_ability(Layer::Ability, attached_object_during_your_turn, have_flying, "During your turn, equipped creature has flying."),
    ],
    ..oracle::HOOKBLADE
};
