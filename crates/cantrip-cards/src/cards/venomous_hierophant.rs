use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Mill three cards" (CR 701.17a): the top three cards of the controller's library go to their graveyard.
fn mill_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 3);
    Ok(())
}

// Deathtouch is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, mill_three, "When this creature enters, mill three cards.")],
    ..oracle::VENOMOUS_HIEROPHANT
};
