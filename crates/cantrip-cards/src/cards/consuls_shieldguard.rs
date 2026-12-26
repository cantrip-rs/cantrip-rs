use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{THIS_ATTACKS, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature gains indestructible until end of
/// turn." (CR 603.2, 118.12, 608.2c, 702.12): the target is chosen as the trigger goes on the stack, and the payment is made as it
/// resolves.
fn pay_so_another_attacker_is_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("PayEnergy", "pay {cost} so another target attacking creature gains indestructible?", "", "Pay {cost}", "Don't pay");
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(1), &QUESTION)? {
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            THIS_ATTACKS,
            pay_so_another_attacker_is_indestructible,
            "Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature gains indestructible until end of turn.",
        )
        .targets(&[targets::ANOTHER_ATTACKING_CREATURE]),
    ],
    ..oracle::CONSULS_SHIELDGUARD
};
