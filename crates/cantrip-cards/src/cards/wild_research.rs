use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{discard_at_random, library, select};
use cantrip_oracle as oracle;

/// "An instant card" (CR 205.2a), which a search may leave unfound (CR 701.23b).
fn instant(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Instant))
}

const INSTANT: select::Part = select::part(&(instant as SelectFn), 0, "");
const INSTANT_CARD: select::Selection = select::Selection::of(select::up_to(1), &[INSTANT]).called("instant");

/// "Search your library for [a card] and reveal that card. Put it into your hand, then discard a card at random. Then shuffle."
/// (CR 701.23a, 701.20a, 701.9b, 701.24a): the card found is in the hand before the discard, so it may be the one discarded, and
/// the discard and the shuffle happen whether or not a card was found.
fn search_then_discard_at_random(g: &mut dyn Game, item: &StackItem, rule: select::Selection) -> Result<(), Suspend> {
    let me = item.controller;
    let found = library::search(g, me, me, item.object, SearchDestination::Hand, rule)?;
    library::put_found_into_hand(g, me, &found, true);
    g.end_sentence();
    discard_at_random(g, me, 1);
    g.end_sentence();
    g.shuffle(me);
    Ok(())
}

fn for_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_then_discard_at_random(g, item, select::ENCHANTMENT_CARD)
}

fn for_an_instant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_then_discard_at_random(g, item, INSTANT_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{W}"),
            for_an_enchantment,
            "{1}{W}: Search your library for an enchantment card and reveal that card. Put it into your hand, then discard a card at random. Then shuffle.",
        ),
        ability(
            cost("{1}{U}"),
            for_an_instant,
            "{1}{U}: Search your library for an instant card and reveal that card. Put it into your hand, then discard a card at random. Then shuffle.",
        ),
    ],
    ..oracle::WILD_RESEARCH
};
