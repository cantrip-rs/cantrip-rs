use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{choose, select, top_of_library};
use cantrip_oracle as oracle;

/// The keywords a card may be chosen for, in the order the card names them.
const KEYWORDS: [Keyword; 12] = [
    Keyword::Flying,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Haste,
    Keyword::Hexproof,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Menace,
    Keyword::Reach,
    Keyword::Trample,
    Keyword::Vigilance,
];

/// "Hexproof from [quality]" is hexproof to what looks for a card with it (CR 702.11e).
fn has(q: &dyn Query, card: ObjectId, slot: usize) -> bool {
    let c = q.chars(card);
    c.has(KEYWORDS[slot]) || (KEYWORDS[slot] == Keyword::Hexproof && c.hexproof_from != HexproofFrom::NONE)
}

/// One card for each keyword, and a card of several is chosen for one of them alone (the ruling).
fn one_for_each_keyword(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_card_to_a_slot(choice, KEYWORDS.len(), |card, slot| has(q, card, slot))
}

const ONE_FOR_EACH: Part = select::part(&(one_for_each_keyword as SelectFn), 0, "one for each keyword");

/// "Reveal the top seven cards of your library. Choose from among them a card with flying, a card with first strike, and so on" (CR
/// 701.20a, 608.2d): no "may", so as many as can be. "Put one of the chosen cards onto the battlefield, the other chosen cards into your
/// hand, and the rest into your graveyard" (CR 608.2c).
fn adapt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 7);
    g.reveal(you, &revealed);
    g.end_sentence();
    let with_one: Vec<ObjectId> = revealed.iter().copied().filter(|&card| (0..KEYWORDS.len()).any(|slot| has(g, card, slot))).collect();
    let rule = select::cards(select::as_many_as_can(KEYWORDS.len() as u32)).with(ONE_FOR_EACH);
    let chosen = choose::select(g, you, item.object, Purpose::Choose, with_one, rule)?;
    g.end_sentence();
    let one = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, chosen.clone(), select::cards(select::exactly(1)))?;
    let entering: Vec<_> = one.iter().map(|&card| (card, you, false, you)).collect();
    let others: Vec<ObjectId> = chosen.iter().copied().filter(|card| !one.contains(card)).collect();
    let rest: Vec<ObjectId> = revealed.into_iter().filter(|card| !chosen.contains(card)).collect();
    g.put_onto_battlefield_and_into_hand(&entering, &others, MoveReason::Other, true)?;
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], adapt), ..oracle::SELECTIVE_ADAPTATION };
