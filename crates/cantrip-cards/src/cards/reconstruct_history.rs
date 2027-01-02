use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target planeswalker card" in your graveyard.
fn planeswalker_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Planeswalker])
}

/// "Return up to one target artifact card, ..., and up to one target planeswalker card from your graveyard to your hand. Exile
/// Reconstruct History." (CR 115.3, 608.2b, 608.2c): each "target" is chosen on its own, so a card of two of these types may be
/// chosen by two of them and returns once; the cards still legal return together. Exiling itself is its last instruction.
fn reconstruct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut cards = Vec::new();
    for card in targets::legal_objects(g, item) {
        if !cards.contains(&card) {
            cards.push(card);
        }
    }
    g.return_to_hand(&cards);
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD.optional(),
            targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD.optional(),
            targets::INSTANT_CARD_IN_YOUR_GRAVEYARD.optional(),
            targets::SORCERY_CARD_IN_YOUR_GRAVEYARD.optional(),
            up_to_one(planeswalker_card),
        ],
        reconstruct,
    ),
    ..oracle::RECONSTRUCT_HISTORY
};
