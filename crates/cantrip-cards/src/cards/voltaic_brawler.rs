use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_ATTACKS, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may pay {E}. If you do, it gets +1/+1 and gains trample until end of turn." (CR 603.2,
/// 118.12, 107.14, 702.19): the payment is made as the trigger resolves, and the pump and trample happen only if it is paid.
fn pay_energy_for_plus_one_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("PayEnergy", "pay {cost} so {subject} gets +1/+1 and gains trample?", "", "Pay {cost}", "Don't pay");
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(1), &QUESTION)? {
        effects::this_gets_and_gains_trample::<1, 1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            THIS_ATTACKS,
            pay_energy_for_plus_one_and_trample,
            "Whenever this creature attacks, you may pay {E}. If you do, it gets +1/+1 and gains trample until end of turn.",
        ),
    ],
    ..oracle::VOLTAIC_BRAWLER
};
