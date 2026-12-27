use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{statics, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "{cost} to draw that many cards?", "If you do, draw that many cards", "Pay {cost}", "Don't pay");

/// "Equipped creature has flying and lifelink." (CR 702.9, 702.15, layer 6).
fn have_flying_and_lifelink(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(view, source, chars);
    statics::have_lifelink(view, source, chars);
}

/// "You may pay X life, where X is its power. If you do, draw X cards." (CR 118.12, 119.4, 608.2h): the power the creature
/// last had on the battlefield, zero if negative (CR 107.1b); exactly that much life or none (the ruling).
fn may_pay_its_power_in_life_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dead) = item.subject else { return Ok(()) };
    let x = targets::power_or_last_known(g, dead).max(0) as u32;
    if g.may_pay(g.item_asker(item, item.controller), item.object, life(x), &PAY)? {
        g.draw(item.controller, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
            may_pay_its_power_in_life_to_draw,
            "Whenever equipped creature dies, you may pay X life, where X is its power. If you do, draw X cards.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, have_flying_and_lifelink, "Equipped creature has flying and lifelink.")],
    ..oracle::MASK_OF_GRISELBRAND
};
