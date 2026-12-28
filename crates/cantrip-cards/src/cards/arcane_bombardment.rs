use cantrip_api::*;
use cantrip_mechanics::{copy, library, triggers};
use cantrip_oracle as oracle;

/// "Exile an instant or sorcery card at random from your graveyard. Then copy each card exiled with this enchantment. You may
/// cast any number of the copies without paying their mana costs." (CR 406, 607.2a, 707.12): the card is picked as the ability
/// resolves, the spell that triggered it still being on the stack (its ruling); with no card to pick, the cards exiled before
/// are copied all the same (CR 609.3).
fn exile_at_random_then_cast_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g
        .state()
        .graveyard_cards(item.controller)
        .filter(|&id| g.chars(id).is(CardType::Instant) || g.chars(id).is(CardType::Sorcery))
        .collect();
    if let Some(card) = library::random_of(g, &cards) {
        g.exile_with(&[card], g.linked(item), false);
    }
    copy::cast_copies_of_the_cards_exiled_with(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_INSTANT_OR_SORCERY,
        exile_at_random_then_cast_copies,
        "Whenever you cast your first instant or sorcery spell each turn, exile an instant or sorcery card at random from your graveyard. Then copy each card exiled with this enchantment. You may cast any number of the copies without paying their mana costs.",
    )],
    ..oracle::ARCANE_BOMBARDMENT
};
