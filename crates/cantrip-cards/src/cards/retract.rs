use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all artifacts you control to their owner's hand." (CR 400.3, 608.2c): every artifact its controller controls as this
/// resolves, whoever owns it, returned together, each to its owner's hand (CR 108.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    g.return_to_hand(&artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::RETRACT };
