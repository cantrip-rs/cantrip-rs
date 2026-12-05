use cantrip_api::*;
use cantrip_mechanics::{effects, hand, tokens};
use cantrip_oracle as oracle;

/// The card an opponent discarded (CR 701.9a), as it is where the discard put it - one replaced into exile is still a
/// discard, and what it is there is what was discarded. Each card discarded is its own event, so cards discarded at once
/// trigger once each (CR 603.2c). None for this ability's controller's own discards, and for a card put into a hidden zone
/// unrevealed: its characteristics are undefined (CR 701.9c), so it is no card of any kind (`hand::discarded_card`).
fn opponents_discarded_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Chars> {
    match (event, hand::discarded_card(q, event)) {
        (Event::Discarded { player, .. }, Some((_, chars))) if *player != me.controller => chars,
        _ => None,
    }
}

/// "Whenever an opponent discards a creature card": an artifact creature or a land creature card is one too.
fn opponent_discards_a_creature_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    opponents_discarded_card(q, me, event).filter(|chars| chars.is(CardType::Creature)).and(Fired::PLAIN)
}

/// "Whenever an opponent discards a land card": a land creature card is one too.
fn opponent_discards_a_land_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    opponents_discarded_card(q, me, event).filter(|chars| chars.is(CardType::Land)).and(Fired::PLAIN)
}

/// "Whenever an opponent discards a noncreature, nonland card": neither of the two kinds above.
fn opponent_discards_a_noncreature_nonland_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    opponents_discarded_card(q, me, event).filter(|chars| !chars.is(CardType::Creature) && !chars.is(CardType::Land)).and(Fired::PLAIN)
}

/// "Add {B}{B}" (CR 106.4): a triggered ability that triggers on a discard, not on mana, is no mana ability (CR 605.1b); it
/// uses the stack, and the mana is in its controller's pool until the step ends.
fn add_bb(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::B, 2);
    Ok(())
}

/// "Draw a card" (CR 121.1).
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DISCARDED, opponent_discards_a_creature_card),
            tokens::create_zombies::<1>,
            "Whenever an opponent discards a creature card, create a 2/2 black Zombie creature token.",
        ),
        triggered(when_asked(EventMask::DISCARDED, opponent_discards_a_land_card), add_bb, "Whenever an opponent discards a land card, add {B}{B}."),
        triggered(
            when_asked(EventMask::DISCARDED, opponent_discards_a_noncreature_nonland_card),
            draw_a_card,
            "Whenever an opponent discards a noncreature, nonland card, draw a card.",
        ),
    ],
    ..oracle::WASTE_NOT
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
