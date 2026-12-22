use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "Return all enchantment cards from your graveyard to the battlefield." Every such card is put onto the battlefield together,
/// under your control (CR 603.6a). It has no mana cost, so its only cast is suspend 2 for {1}{W} (CR 702.62a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let enchantments: Vec<(ObjectId, PlayerId, bool)> = g
        .state()
        .zone(Zone::graveyard(you))
        .iter()
        .copied()
        .filter(|&card| g.chars(card).is(CardType::Enchantment))
        .map(|card| (card, you, false))
        .collect();
    g.put_all_onto_battlefield_as(&enchantments)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[suspend::ability(mana("{1}{W}"), "Suspend 2\u{2014}{1}{W}")],
    suspend: Some(SuspendDef { count: 2, cost: mana("{1}{W}") }),
    ..oracle::RESURGENT_BELIEF
};
