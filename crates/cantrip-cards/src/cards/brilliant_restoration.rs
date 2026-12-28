use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all artifact and enchantment cards from your graveyard to the battlefield." (CR 608.2d, 110.2a): every such card there
/// as the spell resolves enters together, one event, under your control (CR 603.6a). An Aura chooses what it enchants as it
/// enters, never another card entering with it, and stays in the graveyard with nothing to enchant (CR 303.4f, 303.4g).
fn return_artifacts_and_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| g.chars(card).is(CardType::Artifact) || g.chars(card).is(CardType::Enchantment))
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_artifacts_and_enchantments), ..oracle::BRILLIANT_RESTORATION };
