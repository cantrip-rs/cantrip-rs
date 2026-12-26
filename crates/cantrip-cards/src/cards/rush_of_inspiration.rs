use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "If you don't, discard a card at random", "Pay {cost}", "Don't pay").no_default();

/// "Draw two cards. Then discard a card at random unless you pay {E}{E} (CR 121.1, 701.9b, 118.12a, 107.14)." The payment is made as
/// the spell resolves, after the draw: a player who pays keeps every card drawn, and one who does not discards one at random.
fn draw_two_then_discard_at_random_unless_pay_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    let paid = g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(2), &PAY_QUESTION)?;
    if !paid {
        cantrip_mechanics::discard_at_random(g, item.controller, 1);
    }
    Ok(())
}

/// "This land enters tapped." (CR 614.1d) is the shared enters_tapped; "{T}: Add {U} or {R}." one Blue-or-Red tap (CR 605.1a).
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Blue, Color::Red]), "{T}: Add {U} or {R}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::CRACKLING_FALLS
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_two_then_discard_at_random_unless_pay_energy),
    back: Some(&BACK),
    ..oracle::RUSH_OF_INSPIRATION
};
