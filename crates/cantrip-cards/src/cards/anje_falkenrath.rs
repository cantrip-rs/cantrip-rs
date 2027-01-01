use cantrip_api::*;
use cantrip_mechanics::{effects, madness, triggers};
use cantrip_oracle as oracle;

/// "Whenever you discard a card, if it has madness" (CR 701.9a, 603.4): the discard is one `Discarded` event, and the card has
/// madness of its own or from a permanent (Falkenrath Gorger; `Query::has_madness`). One put into a hidden zone unrevealed has no
/// characteristics, so no madness (CR 701.9c).
fn you_discard_a_card_with_madness(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Discarded { card, undefined: false, .. } = event else { return None };
    triggers::you_discard(q, me, event).filter(|_| q.has_madness(*card))
}

/// "If it has madness, untap Anje Falkenrath" (CR 603.4, 701.26b): asked again of the card as it is now - in the graveyard, if its
/// madness ability put it there (CR 400.7k) - or as it last was, if it has been cast (CR 608.2h).
fn untap_if_it_has_madness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    if g.has_madness(madness::discarded_card_now(g, card)) { effects::untap_self(g, item) } else { Ok(()) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{T}, Discard a card: Draw a card."),
        triggered(
            when_asked(EventMask::DISCARDED, you_discard_a_card_with_madness),
            untap_if_it_has_madness,
            "Whenever you discard a card, if it has madness, untap Anje Falkenrath.",
        ),
    ],
    ..oracle::ANJE_FALKENRATH
};
