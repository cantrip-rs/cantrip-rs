use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects};
use cantrip_oracle as oracle;

static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "", "Pay {cost}", "Decline");

/// "Draw three cards. Then if any player pays {2}, discard three cards" (CR 121.1, 118.12, 101.4): each player in turn order from the
/// active player may pay {2}, those after one who paid too (the 2004-10-04 ruling), and the spell's controller discards three cards
/// once, however many paid.
fn draw_three_then_discard_three_if_anyone_pays(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 3);
    if effects::any_player_pays(g, item, cost("{2}"), &PAY_QUESTION)? {
        discard_chosen(g, item.controller, item.object, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_three_then_discard_three_if_anyone_pays),
    ..oracle::RHYSTIC_SCRYING
};
