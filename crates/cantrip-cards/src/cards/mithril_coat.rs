use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip};
use cantrip_mechanics::statics::have_indestructible;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When Mithril Coat enters, attach it to target legendary creature you control." Not an equip ability (ruling
        // 2023-06-16), so no cost and no timing restriction; the shared attach does nothing if the target is illegal.
        triggered(THIS_ENTERS, attach_to_target, "When Mithril Coat enters, attach it to target legendary creature you control.")
            .targets(&[targets::LEGENDARY_CREATURE_YOU_CONTROL]),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, have_indestructible, "Equipped creature has indestructible.")],
    ..oracle::MITHRIL_COAT
};
