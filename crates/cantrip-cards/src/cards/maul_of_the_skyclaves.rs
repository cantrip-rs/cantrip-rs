use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip};
use cantrip_mechanics::statics::{have_flying_and_first_strike, plus_pt};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 701.3b: it is attached only if the target is still a legal one as this resolves; nothing is otherwise.
        triggered(THIS_ENTERS, attach_to_target, "When this Equipment enters, attach it to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{2}{W}{W}"), "Equip {2}{W}{W}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying_and_first_strike, "Equipped creature gets +2/+2 and has flying and first strike."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has flying and first strike.").continues(),
    ],
    ..oracle::MAUL_OF_THE_SKYCLAVES
};
