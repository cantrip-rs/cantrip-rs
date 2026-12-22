use cantrip_api::*;
use cantrip_mechanics::{spent, targets};
use cantrip_oracle as oracle;

/// "Return target card from your graveyard to your hand. Put up to one other target card from your graveyard on top of your library. Exile
/// Once and Future." (CR 400.3, 608.2b-c): of two targets one of which is no longer legal, the other is still moved.
///
/// "Adamant — If at least three green mana was spent to cast this spell, instead return those cards to your hand and exile Once and Future."
/// (CR 207.2c): both are returned together, and neither goes to the library.
fn return_the_cards_then_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if spent::three::<{ Mana::G as u8 }>(g, item.object) {
        let cards = targets::legal_objects(g, item);
        g.return_to_hand(&cards);
    } else {
        if let Some(card) = targets::object(g, item, 0) {
            g.return_to_hand(&[card]);
        }
        if let Some(card) = targets::object(g, item, 1) {
            g.put_into_library(&[card], LibraryPlace::Top);
        }
    }
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::CARD_IN_YOUR_GRAVEYARD.labelled("Card from your graveyard to return to your hand"),
            targets::UP_TO_ONE_CARD_IN_YOUR_GRAVEYARD_OTHER_THAN_THOSE_CHOSEN,
        ],
        return_the_cards_then_exile_this,
    ),
    ..oracle::ONCE_AND_FUTURE
};
