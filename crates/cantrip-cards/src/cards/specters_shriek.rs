use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You may choose a nonland card from it. If you do, that player exiles that card. If a
/// nonblack card is exiled this way, exile a card from your hand." (CR 701.20a, 608.2d, 701.13a): the card is judged nonblack as it is
/// in exile, so a colorless card is nonblack; a card sent elsewhere instead was not exiled. With no card of your own to exile,
/// nothing more happens (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(opponent)).to_vec();
    if !hand.is_empty() {
        g.reveal(opponent, &hand);
    }
    let black = g.words(item.object).color(Color::Black);
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, hand, select::NONLAND_CARD)?;
    let exiled = g.exile_all(&chosen);
    if !exiled.iter().any(|&card| g.obj(card).zone.is(ZoneKind::Exile) && !g.chars(card).colors.has(black)) {
        return Ok(());
    }
    g.end_sentence();
    let own = g.state().zone(Zone::hand(item.controller)).to_vec();
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, own, select::CARD)?;
    g.exile_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::SPECTERS_SHRIEK };
