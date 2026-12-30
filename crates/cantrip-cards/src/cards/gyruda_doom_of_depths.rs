use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, triggers};
use cantrip_oracle as oracle;

/// "Your starting deck contains only cards with even mana values" (CR 702.139a, 202.3): zero is even, so lands are allowed.
fn only_even_mana_values(q: &dyn Query, deck: &StartingDeck) -> bool {
    deck.cards.iter().all(|&id| choose::mana_value_of_quality(q, id, false))
}

/// "With an even mana value" (CR 202.3), {X} being 0 in a graveyard (CR 202.3e).
fn even_mana_value(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| choose::mana_value_of_quality(q, card, false))
}

/// One creature card with an even mana value, taken if there is one.
const AN_EVEN_CREATURE_CARD: Selection =
    Selection::of(select::as_many_as_can(1), &[select::CREATURE, select::part(&(even_mana_value as SelectFn), 0, "with an even mana value")]);

/// "Each player mills four cards. Put a creature card with an even mana value from among the milled cards onto the battlefield
/// under your control" (CR 701.17a, 608.2d, 110.2a): from any player's four, wherever a replacement effect sent them (CR
/// 701.17c), and not a "may".
fn each_player_mills_four_then_put_an_even_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let milled = library::each_player_mills(g, 4).cards;
    g.end_sentence();
    for card in choose::select(g, you, item.object, Purpose::PutOntoBattlefield, milled, AN_EVEN_CREATURE_CARD)? {
        g.put_onto_battlefield_by(card, you, false, you)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_player_mills_four_then_put_an_even_creature_card,
        "When Gyruda enters, each player mills four cards. Put a creature card with an even mana value from among the milled cards onto the battlefield under your control.",
    )],
    companion: Some(only_even_mana_values),
    ..oracle::GYRUDA_DOOM_OF_DEPTHS
};
