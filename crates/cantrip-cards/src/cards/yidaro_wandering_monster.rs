use cantrip_api::*;
use cantrip_mechanics::{graveyards, triggers};
use cantrip_oracle as oracle;

/// "If you've cycled a card named Yidaro, Wandering Monster four or more times this game" (CR 702.29c, 201.2): every card of that
/// name, whichever it was (the ruling).
fn times_you_cycled_a_yidaro(q: &dyn Query, you: PlayerId) -> usize {
    q.history()
        .select(EventQuery::kind(EventMask::CYCLED).player(you))
        .filter(|record| matches!(record.event, Event::Cycled { card, .. } if q.chars(card).is_named("Yidaro, Wandering Monster")))
        .count()
}

/// "Shuffle it into your library from your graveyard. If you've cycled a card named ... four or more times this game, put it
/// onto the battlefield from your graveyard instead." (CR 614.1a, 701.24c): a card no longer in your graveyard goes nowhere, and
/// below four the library is shuffled all the same (the ruling).
fn shuffle_or_stomp(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let asker = g.item_asker(item, you);
    let there = graveyards::this_card_is_in_your_graveyard(g, &asker);
    if times_you_cycled_a_yidaro(g, you) >= 4 {
        if there {
            g.put_onto_battlefield(item.object, you, false)?;
        }
    } else if there {
        g.put_into_library(&[item.object], LibraryPlace::ShuffledIn);
    } else {
        g.shuffle(you);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{1}{R}"), "Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            shuffle_or_stomp,
            "When you cycle this card, shuffle it into your library from your graveyard. If you've cycled a card named Yidaro, Wandering Monster four or more times this game, put it onto the battlefield from your graveyard instead.",
        ),
    ],
    ..oracle::YIDARO_WANDERING_MONSTER
};
