use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayLife", "pay {cost}?", "If you do, draw that many cards", "Pay {cost}", "Don't pay");

/// "You may pay X life, where X is the number of opponents that were dealt combat damage this turn. If you do, draw X cards." (CR 120.2a,
/// 119.4): counted as this resolves, a player who has left the game since among them (the ruling); exactly X or nothing.
fn pay_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = g
        .state()
        .opponents_ever(you)
        .filter(|&p| g.history().damage_dealt().any(|d| d.target == Target::Player(p) && d.combat))
        .count() as u32;
    if x > 0 && g.may_pay(g.item_asker(item, you), item.object, Cost::pay_life(x), &PAY)? {
        g.end_sentence();
        effects::draw(g, item, x)?;
    }
    Ok(())
}

/// Partner is a deck-building rule (CR 702.124a) with nothing to do in the game.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
        pay_to_draw,
        "At the beginning of each of your postcombat main phases, you may pay X life, where X is the number of opponents that were dealt combat damage this turn. If you do, draw X cards.",
    )],
    ..oracle::TYMNA_THE_WEAVER
};
