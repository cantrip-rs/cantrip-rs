use cantrip_api::*;
use cantrip_mechanics::triggers::is_historic;
use cantrip_oracle as oracle;

/// "Return each nonland permanent that's not historic to its owner's hand." (CR 700.6, 400.3): every permanent that is no land
/// and is no artifact, legendary permanent or Saga, whoever controls it, all at once.
fn return_the_unhistoric(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let returning: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| !g.chars(id).is(CardType::Land) && !is_historic(g, id))
        .collect();
    g.return_to_hand(&returning);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_the_unhistoric), ..oracle::DESYNCHRONIZATION };
