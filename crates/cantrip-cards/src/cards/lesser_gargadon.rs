use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers::THIS_ATTACKS_OR_BLOCKS;
use cantrip_oracle as oracle;

/// "Sacrifice a land" (CR 701.21a): its controller chooses one land they control, or takes the only one there is. With no
/// land, nothing happens.
fn sacrifice_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Land)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS_OR_BLOCKS, sacrifice_a_land, "Whenever this creature attacks or blocks, sacrifice a land.")],
    ..oracle::LESSER_GARGADON
};
