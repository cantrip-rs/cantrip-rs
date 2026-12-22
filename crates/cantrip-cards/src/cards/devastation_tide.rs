use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all nonland permanents to their owners' hands." (CR 400.3): every nonland permanent on the battlefield as it resolves,
/// returned together, each to its owner's hand (CR 108.3). Miracle {1}{U} (CR 702.94a) is the core's.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let nonland: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.return_to_hand(&nonland);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    miracle: Some(mana("{1}{U}")),
    ..oracle::DEVASTATION_TIDE
};
