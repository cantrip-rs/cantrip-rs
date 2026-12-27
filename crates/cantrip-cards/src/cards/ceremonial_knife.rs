use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    // "Whenever this creature deals combat damage, create a Blood token" (CR 603.2, 510.2): the equipped creature's own ability,
    // so its controller gets the Blood token for combat damage to a player or to a creature, one token however many creatures it
    // damages at once.
    delayed: &[triggered(
        triggers::THIS_DEALS_COMBAT_DAMAGE,
        |g, item| tokens::create_blood(g, item.controller),
        "Whenever this creature deals combat damage, create a Blood token.",
    )
    .once_per_batch()],
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Equipped creature gets +1/+0 and has \"Whenever this creature deals combat damage, create a Blood token.\""),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has \"Whenever this creature deals combat damage, create a Blood token.\"").continues(),
    ],
    ..oracle::CEREMONIAL_KNIFE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
