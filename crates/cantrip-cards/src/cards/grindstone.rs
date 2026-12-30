use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target player mills two cards. If two cards that share a color were milled this way, repeat this process." (CR 701.17a,
/// 608.2c): each pass is one simultaneous mill, and any two of the cards milled that share a color repeat it, however many a
/// replacement effect made it (The Water Crystal) and wherever they went (Rest in Peace exiles them, Progenitus is shuffled into the
/// library: the owner's ruling, 2026-12-29). Colorless cards share no color (CR 105.2c), and one card milled or none, the library being
/// short, is no two cards. With nothing left in the library but cards that are shuffled into it again it repeats for ever, and the game
/// is a draw (CR 104.4b, `Game::reached_event_limit`).
fn grind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(who) = item.target(0).player() else { return Ok(()) };
    loop {
        let milled = g.mill_result(who, 2).milled;
        if g.reached_event_limit() || !library::two_milled_cards_share(&milled, |a, b| g.chars(a).colors.intersects(g.chars(b).colors)) {
            return Ok(());
        }
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}, {T}"), grind, "{3}, {T}: Target player mills two cards. If two cards that share a color were milled this way, repeat this process.")
        .targets(&[targets::PLAYER])],
    ..oracle::GRINDSTONE
};
