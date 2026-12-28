use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Return all legendary permanent cards from your graveyard to the battlefield." (CR 110.2a, 110.4a, 205.4a): every one there as this
/// resolves enters at once, under your control, an Aura among them choosing what it enchants as it enters (CR 303.4f).
/// Those the legend rule takes are put back afterwards (CR 704.5j).
fn return_all_legendary_permanent_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| {
            let chars = g.chars(card);
            chars.supertypes.legendary && targets::is_permanent_card(&chars)
        })
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_all_legendary_permanent_cards), ..oracle::PRIMEVALS_GLORIOUS_REBIRTH };
