use cantrip_api::*;
use cantrip_mechanics::each_opponent_sacrifices;
use cantrip_mechanics::triggers::THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_DIES;
use cantrip_oracle as oracle;

/// "each opponent sacrifices a creature of their choice." (CR 701.21a, 101.4)
fn edict(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))
}

/// "Whenever this creature or another creature you control dies, ..." - a leaves-the-battlefield trigger that looks back in time
/// (CR 603.10a): this creature counts when it dies itself, and once more for each other creature of yours that dies with it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_DIES,
        edict,
        "Whenever this creature or another creature you control dies, each opponent sacrifices a creature of their choice.",
    )],
    ..oracle::BUTCHER_OF_MALAKIR
};
