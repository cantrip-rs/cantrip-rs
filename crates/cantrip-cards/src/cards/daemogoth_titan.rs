use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers::THIS_ATTACKS_OR_BLOCKS;
use cantrip_oracle as oracle;

/// "Sacrifice a creature" (CR 701.21a): its controller chooses one creature they control, this one included, or takes the only one there is.
fn sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Creature)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS_OR_BLOCKS, sacrifice_a_creature, "Whenever this creature attacks or blocks, sacrifice a creature.")],
    ..oracle::DAEMOGOTH_TITAN
};
