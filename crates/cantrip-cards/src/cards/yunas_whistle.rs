use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on
/// the bottom of your library in a random order. When you reveal a creature card this way, ..." (CR 701.20a, 603.12): X, the
/// card's mana value (an {X} in it is 0, the ruling), is read off the card as it is revealed. With no creature card the whole
/// library is revealed and reordered and nothing triggers.
fn reveal_until_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (found, rest) = library::reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Creature));
    let mana_value = found.map(|card| g.mana_value(card));
    if let Some(card) = found {
        g.return_to_hand_revealed(&[card]);
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    if let Some(x) = mana_value {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(this, 0), Target::None, x);
    }
    Ok(())
}

/// "Put X +1/+1 counters on target creature you control" (CR 122.1, 608.2b): X came with the trigger.
fn x_counters_on_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_until_a_creature),
    delayed: &[delayed_trigger(
        x_counters_on_the_target,
        "When you reveal a creature card this way, put X +1/+1 counters on target creature you control, where X is the mana value of that card.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::YUNAS_WHISTLE
};
