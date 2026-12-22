use cantrip_api::*;
use cantrip_mechanics::{party, targets};
use cantrip_oracle as oracle;

/// "Synchronized Spellcraft deals 4 damage to target creature and X damage to that creature's controller, where X is the number of
/// creatures in your party" (CR 120.3, 608.2h, 700.8a): one instruction, so both are dealt at once. X is counted as the spell
/// resolves, before the creature dies, and the controller is the one the creature has then. With the creature an illegal target
/// the spell does nothing, to its controller either (CR 608.2b).
fn four_to_creature_and_party_to_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = party::size(g, item.controller);
    let controller = g.controller(creature);
    g.damage_together(&[(item.object, Target::Object(creature), 4), (item.object, Target::Player(controller), x)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], four_to_creature_and_party_to_its_controller),
    ..oracle::SYNCHRONIZED_SPELLCRAFT
};
