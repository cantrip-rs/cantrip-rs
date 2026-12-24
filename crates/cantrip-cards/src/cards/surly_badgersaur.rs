use cantrip_api::*;
use cantrip_mechanics::{effects, fight, hand, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you discard a [kind of] card" (CR 701.9a, 603.2): the trigger is about that card, judged as it is where the discard put it.
/// One a replacement put into a hidden zone unrevealed has no characteristics, so it is no card of any kind (`hand::discarded_card`).
fn you_discard_a_card(q: &dyn Query, me: &Asker, event: &Event, kind: fn(&Chars) -> bool) -> Option<Fired> {
    match (event, hand::discarded_card(q, event)) {
        (Event::Discarded { player, card, .. }, Some((_, Some(chars)))) if *player == me.controller && kind(&chars) => {
            Fired::about(Target::Object(*card))
        }
        _ => None,
    }
}

/// "A land card": a land creature card is one too, so it counts here as well as for a creature card.
fn you_discard_a_land_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_discard_a_card(q, me, event, |chars| chars.is(CardType::Land))
}

/// "A noncreature, nonland card": neither of the two kinds above.
fn you_discard_a_noncreature_nonland_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_discard_a_card(q, me, event, |chars| !chars.is(CardType::Creature) && !chars.is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DISCARD_A_CREATURE_CARD,
            effects::plus_one_counter_on_this,
            "Whenever you discard a creature card, put a +1/+1 counter on this creature.",
        ),
        triggered(
            when_asked(EventMask::DISCARDED, you_discard_a_land_card),
            tokens::create_a_treasure,
            "Whenever you discard a land card, create a Treasure token.",
        ),
        triggered(
            when_asked(EventMask::DISCARDED, you_discard_a_noncreature_nonland_card),
            fight::this_fights_first_target,
            "Whenever you discard a noncreature, nonland card, this creature fights up to one target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()]),
    ],
    ..oracle::SURLY_BADGERSAUR
};
