use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{BEGINNING_OF_YOUR_COMBAT, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, you may pay {E}. If you do, another target creature you control gets +1/+0 and gains
/// haste until end of turn." (CR 603.2, 118.12, 608.2c, 702.10): the target is chosen as the trigger goes on the stack, and the
/// payment is made as it resolves.
fn pay_energy_so_another_creature_gets_plus_one_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("PayEnergy", "pay {cost} so another target creature you control gets +1/+0 and haste?", "", "Pay {cost}", "Don't pay");
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(1), &QUESTION)? {
        effects::target_creature_gets_and_gains_haste::<1, 0>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            pay_energy_so_another_creature_gets_plus_one_and_haste,
            "At the beginning of combat on your turn, you may pay {E}. If you do, another target creature you control gets +1/+0 and gains haste until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::CONDUIT_GOBLIN
};
