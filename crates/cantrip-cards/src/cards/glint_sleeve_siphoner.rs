use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_ENTERS_OR_ATTACKS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may pay {E}{E}. If you do, you draw a card and you lose 1 life." (CR 503.1a, 603.2, 118.12):
/// the payment is made as the trigger resolves, and the draw and life loss happen only if it is paid.
fn pay_energy_to_draw_and_lose_one_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("PayEnergy", "pay {cost} to draw a card and lose 1 life?", "", "Pay {cost}", "Don't pay");
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(2), &QUESTION)? {
        effects::draw(g, item, 1)?;
        g.lose_life(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS_OR_ATTACKS, effects::you_get_energy::<1>, "Whenever this creature enters or attacks, you get {E} (an energy counter)."),
        triggered(YOUR_UPKEEP, pay_energy_to_draw_and_lose_one_life, "At the beginning of your upkeep, you may pay {E}{E}. If you do, you draw a card and you lose 1 life."),
    ],
    ..oracle::GLINT_SLEEVE_SIPHONER
};
