use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::select::{up_to, Part, Selection};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "A creature card with deathtouch, hexproof, reach, or trample": a creature card that has one of those keywords. The keywords
/// read are the card's own, as it is in the library: a card that only grants one of them does not qualify (ruling 2012-07-01),
/// and "hexproof from [quality]" is hexproof (CR 702.11e).
fn creature_with_a_listed_keyword(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        let hexproof = chars.has(Keyword::Hexproof) || !chars.hexproof_from.is_empty();
        chars.is(CardType::Creature) && (hexproof || [Keyword::Deathtouch, Keyword::Reach, Keyword::Trample].into_iter().any(|k| chars.has(k)))
    })
}

const CREATURE_WITH_A_LISTED_KEYWORD: Part = part(&(creature_with_a_listed_keyword as SelectFn), 0, "");

/// One such card, or none: a search for a quality may find nothing (CR 701.23b).
const KEYWORD_CREATURE_CARD: Selection =
    Selection::of(up_to(1), &[CREATURE_WITH_A_LISTED_KEYWORD]).called("creature card with deathtouch, hexproof, reach, or trample");

/// "When this creature enters, search your library for a creature card with deathtouch, hexproof, reach, or trample and reveal it.
/// Shuffle and put that card on top." (CR 701.20, 701.23, 701.24): the card is revealed while it is still in the library, the
/// search may find nothing (CR 701.23b), and the library is shuffled and the card, if any, put on top.
fn search_for_a_keyword_creature_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_top(g, item.controller, item.object, KEYWORD_CREATURE_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search_for_a_keyword_creature_on_top,
        "When this creature enters, search your library for a creature card with deathtouch, hexproof, reach, or trample and reveal it. Shuffle and put that card on top.",
    )],
    ..oracle::MWONVULI_BEAST_TRACKER
};
