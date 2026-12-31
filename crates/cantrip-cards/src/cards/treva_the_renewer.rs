use cantrip_api::*;
use cantrip_mechanics::{choose_color, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT};
use cantrip_oracle as oracle;

const PAY_TWO_WHITE: Question = Question::new("Pay", "pay {2}{W}?", "", "Pay {2}{W}", "Don't pay").no_default();

/// "You may pay {2}{W}. If you do, choose a color, then you gain 1 life for each permanent of that color" (CR 118.12, 608.2d,
/// 105.1): the controller alone decides whether to pay, and the color is chosen only if they paid. The permanents counted are
/// those on the battlefield as the ability resolves, Treva among them if it is that color (CR 608.2h).
fn pay_two_white_then_gain_life_per_permanent_of_a_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), item.object, cost("{2}{W}"), &PAY_TWO_WHITE)? {
        return Ok(());
    }
    let color = choose_color(g, you, item.object)?;
    let permanents = g.state().battlefield().iter().filter(|&&id| g.chars(id).colors.has(color)).count();
    g.gain_life(you, permanents as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        pay_two_white_then_gain_life_per_permanent_of_a_chosen_color,
        "Whenever Treva deals combat damage to a player, you may pay {2}{W}. If you do, choose a color, then you gain 1 life for each permanent of that color.",
    )],
    ..oracle::TREVA_THE_RENEWER
};
