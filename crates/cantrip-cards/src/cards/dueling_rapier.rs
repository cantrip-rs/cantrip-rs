use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this Equipment enters, attach it to target creature you control." (CR 701.3a): the attach is the whole
/// effect, so a target that has left the battlefield or changed control makes it do nothing (CR 608.2b). Flash is a core
/// keyword read from the content JSON, so the card can be cast on another player's turn (CR 702.8).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, attach_to_target, "When this Equipment enters, attach it to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.")],
    ..oracle::DUELING_RAPIER
};
