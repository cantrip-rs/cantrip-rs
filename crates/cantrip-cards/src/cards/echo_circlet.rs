use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_oracle as oracle;

/// "Equipped creature can block an additional creature each combat" (CR 509.1a) as a `CardDef::block_capacities` entry: read while
/// blockers are declared, so it is the creature the Circlet is attached to at that moment.
fn equipped_creature_can_block_an_additional_creature(q: &dyn Query, source: ObjectId, blocker: ObjectId) -> Option<BlockCapacity> {
    (q.obj(source).attached_to == Some(blocker)).then_some(BlockCapacity::Additional(1))
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    block_capacities: &[equipped_creature_can_block_an_additional_creature],
    ..oracle::ECHO_CIRCLET
};
