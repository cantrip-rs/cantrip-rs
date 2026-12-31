use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchanted creature can block any number of creatures." (CR 509.1a) as a `CardDef::block_capacities` entry: the creature
/// this is attached to as blockers are declared.
fn enchanted_creature_can_block_any_number(q: &dyn Query, source: ObjectId, blocker: ObjectId) -> Option<BlockCapacity> {
    (q.attached_to(source) == Some(blocker)).then_some(BlockCapacity::AnyNumber)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_capacities: &[enchanted_creature_can_block_any_number],
    ..oracle::ENTANGLER
};
