use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, flashback, tokens};
use cantrip_oracle as oracle;

/// "Draw two cards, then discard a card and you lose 2 life. Create X tapped 2/2 black Zombie Druid creature tokens, where X is the number
/// of cards that were put into your graveyard from your hand or library this turn" (CR 608.2c, 608.2h): the card just discarded among
/// them, and one that has left the graveyard since still counted. This spell came from the stack.
fn draw_discard_then_create_druids(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 2);
    discard_chosen(g, you, item.object, 1)?;
    g.lose_life(you, 2);
    let from_hand_or_library = |r: &&Record| {
        matches!(r.event, Event::ZoneChange { from, to, .. }
            if from.player == you && to.player == you && (from.is(ZoneKind::Hand) || from.is(ZoneKind::Library)))
    };
    let x = g.history().select(EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Graveyard).this_turn()).filter(from_hand_or_library).count();
    tokens::create_tapped(g, you, &tokens::ZOMBIE_DRUID, x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_discard_then_create_druids),
    ways: &[flashback::way(cost("{5}{B}"), "Flashback {5}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::WELCOME_THE_DEAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DRUID];
