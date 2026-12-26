use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. If it's paired with a creature, that creature also gets +2/+2 until end of turn."
/// (CR 611.2a, 702.95b): the pair is read as the second sentence resolves; the partner gets the bonus only if it is still paired.
fn pump_and_pump_its_partner(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 2>(g, item)?;
    g.end_sentence();
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if let Some(partner) = g.paired_with(creature) {
        pump(g, item.object, partner, 2, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_and_pump_its_partner),
    ..oracle::JOINT_ASSAULT
};
