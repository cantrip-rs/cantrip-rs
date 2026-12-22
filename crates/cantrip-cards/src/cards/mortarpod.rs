use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{2}"), "Equip {2}")],
    // The ability is the equipped creature's own (CR 613.1f): its controller sacrifices that creature, which deals the damage.
    delayed: &[ability(SACRIFICE_THIS, effects::damage_first_target::<1>, "Sacrifice this creature: This creature deals 1 damage to any target.").targets(&[targets::ANY])],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<0, 1>, "Equipped creature gets +0/+1."),
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Equipped creature has \"Sacrifice this creature: This creature deals 1 damage to any target.\""),
    ],
    ..oracle::MORTARPOD
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
