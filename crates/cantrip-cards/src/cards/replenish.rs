use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all enchantment cards from your graveyard to the battlefield." The cards in your graveyard as the spell resolves (the
/// ruling, 2004-10-04) enter together, under your control (CR 603.6a, 110.2a). An Aura chooses what it enchants as it enters,
/// only among what was on the battlefield before, and stays in the graveyard with nothing to enchant (CR 303.4f, 303.4g).
fn return_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> =
        g.state().graveyard_cards(you).filter(|&card| g.chars(card).is(CardType::Enchantment)).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_enchantments), ..oracle::REPLENISH };
