use cantrip_api::*;
use cantrip_mechanics::{effects, hand, tokens};
use cantrip_oracle as oracle;

/// "Whenever you discard an Island, Pirate, or Vehicle card" (CR 603.2): each such card discarded is one event, read in the
/// zone it went to (CR 701.9c, `hand::discarded_card`); a card put into a hidden zone unrevealed has no card type to read. The
/// subtypes named are words of Mary's own text, read through `q.words(me.source)` (CR 612.2).
fn you_discard_an_island_pirate_or_vehicle(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match (event, hand::discarded_card(q, event)) {
        (Event::Discarded { player, .. }, Some((_, Some(chars))))
            if *player == me.controller
                && (chars.has_subtype(q.words(me.source).subtype(Subtype::Island))
                    || chars.has_subtype(q.words(me.source).subtype(Subtype::Pirate))
                    || chars.has_subtype(q.words(me.source).subtype(Subtype::Vehicle))) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::draw_then_discard::<1, 1>, "{T}: Draw a card, then discard a card."),
        triggered(
            when_asked(EventMask::DISCARDED, you_discard_an_island_pirate_or_vehicle),
            tokens::create_a_tapped_treasure,
            "Whenever you discard an Island, Pirate, or Vehicle card, create a tapped Treasure token.",
        ),
    ],
    ..oracle::MARY_READ_AND_ANNE_BONNY
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
