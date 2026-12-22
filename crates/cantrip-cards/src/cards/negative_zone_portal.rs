use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// The card is exiled with this artifact (CR 607.2a), which its other ability asks about.
fn exile_and_draw_for_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.chars(card).is(CardType::Creature);
    g.exile_with(&[card], g.linked(item), false);
    g.end_sentence();
    if creature {
        g.draw(item.controller, 1);
    }
    Ok(())
}

/// An intervening "if" (CR 603.4): asked as the upkeep begins and again as the ability resolves.
fn four_or_more_creature_cards_exiled(q: &dyn Query, asker: &Asker) -> bool {
    q.exiled_with(q.linked_to(asker)).into_iter().filter(|&card| q.chars(card).is(CardType::Creature)).count() >= 4
}

/// "A card exiled with it at random" is any of them, a creature card or not. The cards are found by this artifact as it was, once it
/// has been sacrificed too (CR 607.2a, 608.2h).
fn flip_to_keep_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if !won {
        let exiled = g.exiled_with(g.linked(item));
        g.sacrifice(item.controller, &[item.object]);
        if let Some(card) = library::random_of(g, &exiled) {
            g.return_to_hand(&[card]);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}").and(TAP), exile_and_draw_for_a_creature,
            "{2}, {T}: Exile target card from an opponent's graveyard. If it's a creature card, draw a card.")
            .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD]),
        triggered(triggers::YOUR_UPKEEP, flip_to_keep_it,
            "At the beginning of your upkeep, if there are four or more creature cards exiled with this artifact, flip a coin. If you lose the flip, sacrifice this artifact and return a card exiled with it at random to its owner's hand.")
            .condition(four_or_more_creature_cards_exiled),
    ],
    ..oracle::NEGATIVE_ZONE_PORTAL
};
