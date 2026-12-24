use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

const REMOVE_OIL: Question = Question::new(
    "RemoveOilToUntapAndPump",
    "remove an oil counter from this creature to untap it and give it +1/+1 until end of turn?",
    "Untap it and it gets +1/+1 until end of turn",
    "Remove an oil counter",
    "Don't remove",
);

/// "Whenever this creature attacks, you may remove an oil counter from it. If you do, untap it and it gets +1/+1 until end of
/// turn." The choice is offered only while there is an oil counter to remove (CR 118.12, 608.2c); if the creature is no longer
/// there, the untap and the pump do nothing (CR 400.7).
fn may_remove_oil_untap_and_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, remove_counters(CounterKind::Oil, 1), &REMOVE_OIL)? {
        g.one_instruction(&mut |g| {
            effects::untap_self(g, item)?;
            effects::this_gets::<1, 1>(g, item)
        })?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Oil as usize }, 2>),
    abilities: &[triggered(THIS_ATTACKS, may_remove_oil_untap_and_pump, "Whenever this creature attacks, you may remove an oil counter from it. If you do, untap it and it gets +1/+1 until end of turn.")],
    ..oracle::LATTICE_BLADE_MANTIS
};
