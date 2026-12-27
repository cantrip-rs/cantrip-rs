use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{tokens, triggers::deals_combat_damage_to_a_creature};
use cantrip_oracle as oracle;

/// "Whenever equipped creature deals combat damage to a creature" (CR 510.2, 603.2): the trigger Stinkweed Imp has for itself, asked of
/// the creature this Equipment is attached to, once for each creature it damages. The Equipment's controller makes the Food.
fn equipped_creature_deals_combat_damage_to_a_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    deals_combat_damage_to_a_creature(q, q.attached_to(source)?, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, equipped_creature_deals_combat_damage_to_a_creature),
            tokens::create_a_food_token,
            "Whenever equipped creature deals combat damage to a creature, create a Food token.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1.")],
    ..oracle::GIANTS_SKEWER
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
