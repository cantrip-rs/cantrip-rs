use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_oracle as oracle;

/// "+X/+X, where X is the greatest mana value among your commanders" (CR 613.4c, 202.3, 903.3): the commanders the Armor's
/// controller owns, whichever zone they are in and whoever controls them (the ruling), each with the mana value it has there;
/// 0 without one. `Obj::became` leaves out the objects a commander was before it changed zones (CR 400.7). A phased-out
/// commander is treated as though it does not exist (CR 702.26b).
fn plus_x_for_your_greatest_commander(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let you = state.obj(source).controller;
    let x = (0..state.objects.len() as u32)
        .map(ObjectId)
        .filter(|&id| {
            let o = state.obj(id);
            o.commander && o.owner == you && o.became.is_none() && o.marks.phased.is_none()
        })
        .map(|id| q.mana_value(id, &q.chars(id)))
        .max()
        .unwrap_or(0) as i32;
    chars.power = chars.power.map(|v| v + x);
    chars.toughness = chars.toughness.map(|v| v + x);
}

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{4}"), "Equip {4}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_x_for_your_greatest_commander,
        "Equipped creature gets +X/+X, where X is the greatest mana value among your commanders.",
    )],
    ..oracle::TANGLEWEAVE_ARMOR
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
