use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you discard a card, if it has madness" (CR 701.9a, 603.4): the discard is one `Discarded` event, and the card's madness
/// cost is on its card definition (`CardDef::madness`), read through the discarded object as `madness::paid` reads a spell.
fn you_discard_a_card_with_madness(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Discarded { card, .. } = event else { return None };
    triggers::you_discard(q, me, event).filter(|_| q.card(q.obj(*card).card).madness.is_some())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{T}, Discard a card: Draw a card."),
        triggered(
            when_asked(EventMask::DISCARDED, you_discard_a_card_with_madness),
            effects::untap_self,
            "Whenever you discard a card, if it has madness, untap Anje Falkenrath.",
        ),
    ],
    ..oracle::ANJE_FALKENRATH
};
