use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Put X +1/+1 counters on target creature you control. It deals damage equal to its power to each other creature." X is the
/// number chosen (CR 107.3a). The counters go on first, in order (CR 608.2c), so the damage is read from the power the creature
/// has with them on (CR 122.1), as Showstopping Surprise and Nibelheim Aflame read theirs; if the target is illegal as the spell
/// resolves, none of it happens (CR 608.2b). A power of 0 or less deals no damage (CR 120.8).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, item.x as i32);
    g.end_sentence();
    fight::deals_damage_equal_to_its_power_to_each_other_creature(g, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], effect), ..oracle::NOVA_FLAME };
