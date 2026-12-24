use cantrip_api::*;
use cantrip_mechanics::{effects, renown, triggers};
use cantrip_oracle as oracle;

/// "Other attacking creatures you control get +1/+1 until end of turn" (CR 611.2c): the creatures that are attacking under the
/// ability's controller as it resolves, whichever players they attack, and none that attack later.
fn pump_your_other_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (this, you) = (item.object, item.controller);
    effects::pump_creatures_where(g, this, |q, id| id != this && q.is_attacking(id) && q.controller(id) == you, 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        renown::renown::<1>("Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)"),
        triggered(
            triggers::THIS_ATTACKS,
            pump_your_other_attackers,
            "Whenever this creature attacks, if it's renowned, other attacking creatures you control get +1/+1 until end of turn.",
        )
        .condition(renown::this_is_renowned),
    ],
    ..oracle::CONSULS_LIEUTENANT
};
