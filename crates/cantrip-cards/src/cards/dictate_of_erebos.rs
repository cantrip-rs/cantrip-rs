use cantrip_api::*;
use cantrip_mechanics::each_opponent_sacrifices;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_DIES;
use cantrip_oracle as oracle;

/// "each opponent sacrifices a creature of their choice." (CR 701.21a, 101.4)
fn edict(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))
}

/// "Whenever a creature you control dies, ..." - a leaves-the-battlefield trigger that looks back in time (CR 603.6c,
/// 603.10a): once for each creature that died, this enchantment leaving with them included.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_DIES,
        edict,
        "Whenever a creature you control dies, each opponent sacrifices a creature of their choice.",
    )],
    ..oracle::DICTATE_OF_EREBOS
};
