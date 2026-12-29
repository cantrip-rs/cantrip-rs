use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyToReturn", "pay {cost} to return {subject} to the battlefield?", "", "Pay {cost}", "Don't pay");

/// "You get {E}{E}. Then you may pay an amount of {E} equal to that card's mana value. If you do, return it from your graveyard to the
/// battlefield." (CR 107.14, 115.6, 118.12, 202.3): with no card chosen only the energy is gotten. A mana value of 0 is paid with no
/// counters, and is a payment (CR 118.5).
fn two_energy_then_may_pay_to_return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_get_energy::<2>(g, item)?;
    g.end_sentence();
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = g.mana_value(card);
    if g.may_pay(g.item_asker(item, item.controller), card, Cost::pay_energy(amount), &PAY)? {
        effects::return_first_target_to_battlefield(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE_CARD_IN_YOUR_GRAVEYARD.optional()], two_energy_then_may_pay_to_return_it),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::JOLTED_AWAKE
};
