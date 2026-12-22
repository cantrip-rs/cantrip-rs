use cantrip_api::*;
use cantrip_mechanics::{choose, select, suspend, targets, time_travel::time_travel};
use cantrip_oracle as oracle;

/// "[`player` draws] two cards, then [they] may exile a nonland card from [their] hand with a number of time counters on it equal
/// to its mana value." (CR 121.1, 608.2d, 202.3): the card exiled, if one was.
fn draw_two_then_may_exile(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<Option<ObjectId>, Suspend> {
    g.draw(player, 2);
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = choose::select(g, player, item.object, Purpose::Exile, hand, Selection::of(select::up_to(1), &[select::NONLAND]))?;
    let Some(&card) = chosen.first() else { return Ok(None) };
    let counters = g.mana_value(card) as i32;
    Ok(suspend::exile_with_that_many_time_counters(g, card, counters))
}

/// "Draw two cards, then you may exile a nonland card from your hand with a number of time counters on it equal to its mana
/// value. Then target opponent does the same. Cards exiled this way that don't have suspend gain suspend. Time travel."
/// (CR 608.2c, 702.62a, 701.56a): the opponent draws two cards as well, and does so knowing what you did.
fn wedding(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let mut exiled = Vec::new();
    for player in [item.controller, opponent] {
        exiled.extend(draw_two_then_may_exile(g, item, player)?);
        g.end_sentence();
    }
    instruction(g, |g| {
        for &card in &exiled {
            suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
        }
    });
    g.end_sentence();
    time_travel(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], wedding), ..oracle::THE_WEDDING_OF_RIVER_SONG };
