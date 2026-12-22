use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all artifact and enchantment cards from your graveyard to the battlefield." (CR 400.7, 110.2a): every such card there
/// as the spell resolves, entering together under the caster's control. Miracle {3}{W} (CR 702.94a) is the core's.
fn return_all(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = g
        .state()
        .zone(Zone::graveyard(you))
        .iter()
        .copied()
        .filter(|&card| g.chars(card).is(CardType::Artifact) || g.chars(card).is(CardType::Enchantment))
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], return_all),
    miracle: Some(mana("{3}{W}")),
    ..oracle::REDRESS_FATE
};
