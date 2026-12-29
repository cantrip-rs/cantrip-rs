use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyForMenace", "pay {cost} to give the targeted creature +1/+0 and menace until end of turn?", "", "Pay {cost}", "Don't pay");

/// "You may pay {E}. If you do, another target attacking creature gets +1/+0 and gains menace until end of turn." (CR 118.12, 603.3d):
/// the target is chosen as the trigger goes on the stack, before anything is paid.
fn may_pay_for_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(1), &PAY)? {
        effects::target_creature_gets_and_gains(g, item, 1, 0, Keyword::Menace)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            triggers::THIS_ATTACKS,
            may_pay_for_menace,
            "Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature gets +1/+0 and gains menace until end of turn.",
        )
        .targets(&[targets::ANOTHER_ATTACKING_CREATURE]),
    ],
    ..oracle::SMELTED_CHARGEBUG
};
