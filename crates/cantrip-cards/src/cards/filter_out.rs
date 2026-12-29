use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all noncreature, nonland permanents to their owners' hands." (CR 400.3, 108.3): every permanent on the battlefield
/// that is neither a creature nor a land as this resolves, in the layers, whoever controls it, returned together.
fn filter_out(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let returning: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let c = g.chars(id);
            !c.is(CardType::Creature) && !c.is(CardType::Land)
        })
        .collect();
    g.return_to_hand(&returning);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], filter_out), ..oracle::FILTER_OUT };
