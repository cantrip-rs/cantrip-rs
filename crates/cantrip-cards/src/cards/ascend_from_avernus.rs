use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all creature and planeswalker cards with mana value X or less from your graveyard to the battlefield. Exile Ascend
/// from Avernus." (CR 608.2c, 202.3, 101.4): every such card at once, under your control; then the spell itself is exiled.
fn ascend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = item.x;
    let cards: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| {
            let chars = g.chars(card);
            (chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)) && g.mana_value(card) <= x
        })
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], ascend), ..oracle::ASCEND_FROM_AVERNUS };
