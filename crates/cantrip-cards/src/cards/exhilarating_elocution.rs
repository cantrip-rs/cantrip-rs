use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target creature you control. Other creatures you control get +1/+1 until end of turn." (CR 122.1a,
/// 608.2b, 611.2c): the target gets the counters if it is still legal, and if it is not, nothing happens (CR 608.2b). The other
/// creatures are the ones the spell's controller controls besides that target, as they are when it resolves (CR 611.2c), so the
/// target gets no +1/+1. The pump of the others is one instruction (`instruction`), as `pump_other_creatures_you_control` makes it
/// for Syr Alin and Restless Prairie; it cannot use that helper, which would pump the target too.
fn two_counters_on_target_and_pump_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(target, CounterKind::PlusOne, 2);
    g.end_sentence();
    let others: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != target && g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for creature in others {
            pump(g, item.object, creature, 1, 1);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], two_counters_on_target_and_pump_the_others),
    ..oracle::EXHILARATING_ELOCUTION
};
