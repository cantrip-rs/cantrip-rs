use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Each opponent draws a card, then you draw a card for each opponent who drew a card this way." (CR 121.1, 121.2c, 101.4,
/// 608.2c): the opponents draw one after another, the active player first, then in turn order - which is not the order of seats
/// after the caster when the sorcery is cast on an opponent's turn (as though it had flash). "Then" ends the instruction, and who
/// drew is asked of every opponent after all the draws, of what was drawn (`history::drew_since`): an opponent whose draw was
/// replaced or who had no card to draw doesn't count, and one who drew more than one card counts once (the card's rulings,
/// 2022-06-10).
fn each_opponent_draws_then_you_draw_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let before = g.history().head() as usize;
    for &opponent in &opponents {
        g.draw(opponent, 1);
    }
    g.end_sentence();
    let drew = opponents.iter().filter(|&&p| history::drew_since(g.history(), p, before)).count();
    effects::draw(g, item, drew as u32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_opponent_draws_then_you_draw_for_each),
    ..oracle::CUT_A_DEAL
};
