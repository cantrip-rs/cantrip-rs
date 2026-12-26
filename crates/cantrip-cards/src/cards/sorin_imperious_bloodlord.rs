use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains deathtouch and lifelink until end of turn. If it's a Vampire, put a +1/+1 counter on it."
/// (CR 611.2a, 122.6): whether it is a Vampire is asked as this resolves.
fn bless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Deathtouch, Keyword::Lifelink])), Duration::EndOfTurn);
    if g.chars(creature).has_subtype(vampire) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// "A Vampire": any permanent of that type, one of them at most.
const A_VAMPIRE: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Vampire)]).called("Vampire");

/// "You may sacrifice a Vampire. When you do, ..." (CR 603.12): the second sentence is a reflexive trigger, whose target is chosen as it
/// goes on the stack.
fn feed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice_when_you_do(g, item, A_VAMPIRE)
}

/// "Sorin deals 3 damage to any target and you gain 3 life." (CR 120.3, 119.3)
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 3, 3)
}

/// "You may put a Vampire creature card from your hand onto the battlefield." (CR 608.2d): a creature card that is a Vampire.
fn call_a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    hand::may_put_onto_battlefield(g, item.controller, item.object, |card| card.is(CardType::Creature) && card.has_subtype(vampire))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            bless,
            "+1: Target creature you control gains deathtouch and lifelink until end of turn. If it's a Vampire, put a +1/+1 counter on it.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(loyalty(1), feed, "+1: You may sacrifice a Vampire. When you do, Sorin deals 3 damage to any target and you gain 3 life."),
        ability(loyalty(-3), call_a_vampire, "\u{2212}3: You may put a Vampire creature card from your hand onto the battlefield."),
    ],
    delayed: &[delayed_trigger(drain, "When you do, Sorin deals 3 damage to any target and you gain 3 life.").targets(&[targets::ANY])],
    ..oracle::SORIN_IMPERIOUS_BLOODLORD
};
