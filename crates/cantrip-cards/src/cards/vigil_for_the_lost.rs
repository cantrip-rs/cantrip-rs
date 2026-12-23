use cantrip_api::*;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_DIES;
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new("Pay", "pay {X}?", "If you do, gain X life", "Pay {cost}", "Don't pay").no_default();

/// Pay any X; gain X life if paid.
fn pay_x_gain_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(x) = g.may_pay_x(g.item_asker(item, you), item.object, cost("{X}"), PayX::ANY, &PAY_X)? else { return Ok(()) };
    g.gain_life(you, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_DIES,
        pay_x_gain_x,
        "Whenever a creature you control dies, you may pay {X}. If you do, you gain X life.",
    )],
    ..oracle::VIGIL_FOR_THE_LOST
};
