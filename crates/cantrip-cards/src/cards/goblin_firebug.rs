use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Sacrifice a land" (CR 701.21a): its controller chooses one land they control, or the only one there is.
fn sacrifice_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Land)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_LEAVES, sacrifice_a_land, "When this creature leaves the battlefield, sacrifice a land."),
    ],
    ..oracle::GOBLIN_FIREBUG
};
