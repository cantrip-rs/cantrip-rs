use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::ENCHANTED_CREATURE_DEALT_DAMAGE;
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+0 for each opponent you have" (CR 613.4c): the opponents the Equipment's controller has still in
/// the game (CR 800.4a), counted each time the layer is. Only power changes; the toughness is left alone.
fn plus_one_power_per_opponent(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let controller = q.state().obj(source).controller;
    let n = q.state().opponents(controller).count() as i32;
    chars.power = chars.power.map(|v| v + n);
}

/// "Whenever equipped creature is dealt damage, it deals that much damage to any target" (CR 120.3, 608.2h): the equipped
/// creature, the subject of the trigger (the one dealt the damage), is the source of the damage, not the Equipment. The target
/// is slot 0 and the amount is the damage the trigger matched (`.damage_amount()`).
fn equipped_creature_deals_that_much_damage_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        if g.target_legal(item, 0) {
            g.damage(creature, g.state().target(item, 0), item.matched_damage_amount());
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ENCHANTED_CREATURE_DEALT_DAMAGE,
            equipped_creature_deals_that_much_damage_to_target,
            "Whenever equipped creature is dealt damage, it deals that much damage to any target.",
        )
        .damage_amount()
        .targets(&[targets::ANY]),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_power_per_opponent,
        "Equipped creature gets +1/+0 for each opponent you have.",
    )],
    ..oracle::BLAZING_SUNSTEEL
};
