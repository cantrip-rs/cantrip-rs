use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You draw a card for each Mountain and red card in it." (CR 701.20a, 121.1): a card that is
/// both a Mountain and red is one card in it, so it is counted once.
fn reveal_then_draw_for_each_mountain_and_red_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(opponent)).to_vec();
    if !hand.is_empty() {
        g.reveal(opponent, &hand);
    }
    g.end_sentence();
    let mountain = g.words(item.object).subtype(Subtype::Mountain);
    let red = g.words(item.object).color(Color::Red);
    let count = hand.iter().filter(|&&id| g.chars(id).has_subtype(mountain) || g.chars(id).colors.has(red)).count();
    g.draw(item.controller, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], reveal_then_draw_for_each_mountain_and_red_card),
    ..oracle::BALEFUL_STARE
};
