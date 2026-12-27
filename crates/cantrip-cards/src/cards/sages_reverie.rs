use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Each Aura you control that's attached to a creature" (CR 303.4b, 109.5): an Aura attached to a permanent that is a
/// creature, whatever its enchant ability says (the ruling, 2014-11-24), "you" being the controller of this Aura.
fn auras_on_creatures(view: &dyn LayerQuery, source: ObjectId) -> i32 {
    let state = view.state();
    let you = state.obj(source).controller;
    state
        .battlefield()
        .iter()
        .filter(|&&id| {
            state.obj(id).controller == you
                && view.chars(id).has_subtype(Subtype::Aura)
                && state.obj(id).attached_to.is_some_and(|host| view.chars(host).is(CardType::Creature))
        })
        .count() as i32
}

fn gets_for_each(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = auras_on_creatures(view, source);
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "When this Aura enters, draw a card for each Aura you control that's attached to a creature": counted as the ability
/// resolves (CR 608.2h), this Aura among them only while it is still on the battlefield (the ruling, 2014-11-24). "You" is the
/// ability's controller.
fn draw_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).has_subtype(Subtype::Aura) && g.attached_to(id).is_some_and(|host| g.chars(host).is(CardType::Creature)))
        .count() as u32;
    effects::draw(g, item, n)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_ENTERS, draw_for_each, "When this Aura enters, draw a card for each Aura you control that's attached to a creature.")],
    statics: &[static_ability(Layer::PtModify, attached_object, gets_for_each, "Enchanted creature gets +1/+1 for each Aura you control that's attached to a creature.")],
    ..oracle::SAGES_REVERIE
};
