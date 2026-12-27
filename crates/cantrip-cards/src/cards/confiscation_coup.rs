use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyForControl", "pay {cost} to gain control of {subject}?", "", "Pay {cost}", "Don't pay");

/// "You get {E}{E}{E}{E} (four energy counters), then you may pay an amount of {E} equal to that permanent's mana value. If you do,
/// gain control of it." (CR 107.14, 118.12, 202.3). A mana value of 0 is paid with no counters, and is a payment (CR 118.5).
fn get_four_energy_then_may_pay_its_mana_value_for_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    effects::you_get_energy::<4>(g, item)?;
    let amount = g.mana_value(permanent);
    if g.may_pay(g.item_asker(item, item.controller), permanent, Cost::pay_energy(amount), &PAY)? {
        effects::gain_control_of_target(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::ARTIFACT_OR_CREATURE], get_four_energy_then_may_pay_its_mana_value_for_control), ..oracle::CONFISCATION_COUP };
