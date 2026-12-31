use cantrip_api::*;
use cantrip_mechanics::{effects, escape, targets, triggers};
use cantrip_oracle as oracle;

const ESCAPE: &str = "Escape";

/// "Target legendary creature card in your graveyard" (CR 115.1, 205.4a).
fn legendary_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).supertypes.legendary)
}

fn changes_nothing(_: &dyn LayerQuery, _: ObjectId, _: &mut Chars) {}

/// Whether the card has the escape this artifact gives, among the abilities the layers leave it (CR 613.1f).
fn has_been_given_escape(q: &dyn Query, id: ObjectId) -> bool {
    q.chars(id).abilities().filter(|r| r.is_delayed()).any(|r| {
        matches!(q.card(r.card).delayed.get((r.index - AbilityRef::DELAYED) as usize), Some(AbilityDef::Static(s)) if s.text == ESCAPE)
    })
}

/// "The escape cost is equal to its mana cost plus exile three other cards from your graveyard" (CR 702.138a): for its owner, of the card
/// as the spell it would be cast as (CR 601.3e). A card with no mana cost can't be cast so (CR 118.6).
fn escape_cost(q: &dyn Query, asker: &Asker, card: ObjectId, caster: PlayerId) -> Option<Cost> {
    if caster != asker.controller || q.obj(card).owner != caster || !has_been_given_escape(q, card) {
        return None;
    }
    let def = q.card(q.chars(card).card);
    def.has_cost.then(|| escape::cost(def.cost, 3))
}

/// "Target legendary creature card in your graveyard gains escape until end of turn" (CR 611.2a, 613.1f): the ability, and the leave to
/// cast it by `escape_cost` while it has that ability. A card that has left the graveyard since is a new object without it (CR 400.7).
fn it_gains_escape(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, card, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        g.give_a_way_this_turn(item, item.controller, 0, false);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::surveil(g, item, 3), "When this artifact enters, surveil 3."),
        ability(
            TAP,
            it_gains_escape,
            "{T}: Target legendary creature card in your graveyard gains escape until end of turn. The escape cost is equal to its mana cost plus exile three other cards from your graveyard. (You may cast it from your graveyard for its escape cost this turn.)",
        )
        .targets(&[target(legendary_creature_card_in_your_graveyard)]),
    ],
    delayed: &[granted_static(Layer::Ability, changes_nothing, ESCAPE)],
    lasting_ways: &[escape::granted(escape_cost)],
    ..oracle::CONFESSION_DIAL
};
