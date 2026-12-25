use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice a land." (CR 608.2, 701.21a): the controller chooses a land when there is more than one.
fn sacrifice_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Land)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, sacrifice_land, "When this creature enters, sacrifice a land.")],
    ..oracle::FOUL_SPIRIT
};
