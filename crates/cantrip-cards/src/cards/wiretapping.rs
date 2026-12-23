use cantrip_api::*;
use cantrip_mechanics::hideaway_play::play_exiled_card;
use cantrip_mechanics::{effects, hideaway, history, triggers};
use cantrip_oracle as oracle;

/// "Hideaway 5" (CR 702.75a).
fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 5)
}

/// "Whenever you draw your first card during each of your draw steps" (CR 504.1, 603.2).
fn your_first_draw_in_your_draw_step(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if *player == asker.controller && history::first_draw_in_own_draw_step(q, *player) => Fired::PLAIN,
        _ => None,
    }
}

/// "Draw a card. Then if you have nine or more cards in hand, you may play the exiled card without paying its mana cost" (CR
/// 608.2c): the hand is counted after the draw.
fn draw_then_may_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::draw(g, item, 1)?;
    if g.state().zone(Zone::hand(you)).len() >= 9 {
        play_exiled_card(g, item, you)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            hide_a_card,
            "Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)",
        ),
        triggered(
            when_asked(EventMask::DREW, your_first_draw_in_your_draw_step),
            draw_then_may_play,
            "Whenever you draw your first card during each of your draw steps, draw a card. Then if you have nine or more cards in hand, you may play the exiled card without paying its mana cost.",
        ),
    ],
    ..oracle::WIRETAPPING
};
