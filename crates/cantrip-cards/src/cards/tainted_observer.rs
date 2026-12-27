use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

const PAY_TO_PROLIFERATE: Question = Question::new("Proliferate", "pay {cost} to proliferate?", "", "Pay {cost}", "Don't pay");

/// "You may pay {2}. If you do, proliferate." (CR 608.2d, 118.12, 701.34a): asked as the ability resolves.
fn may_pay_to_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY_TO_PROLIFERATE)? {
        effects::proliferate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        may_pay_to_proliferate,
        "Whenever another creature you control enters, you may pay {2}. If you do, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
    )],
    ..oracle::TAINTED_OBSERVER
};
