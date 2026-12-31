//! The Lhurgoyf size: "power is equal to the number of card types among cards in all graveyards and its toughness is
//! equal to that number plus 1" (CR 604.3, 205.2a). Tarmogoyf and Barrowgoyf print it word for word.

use cantrip_api::*;

/// "The number of card types among cards in all graveyards" (CR 205.2a): each type counted once however many cards have it, a card
/// with several types giving each of them. Tarmogoyf's size reads it, and Altar of the Goyf's pump reads it as its ability resolves.
pub fn card_types_in_all_graveyards(state: &GameState, chars_of: impl Fn(ObjectId) -> Chars) -> usize {
    let mut seen = TypeSet::NONE;
    for player in state.seats() {
        for card in state.graveyard_cards(player) {
            for t in chars_of(card).types.iter() {
                seen = seen.with(t);
            }
        }
    }
    seen.iter().count()
}

fn apply(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let types = card_types_in_all_graveyards(q.state(), |card| q.chars(card)) as i32;
    chars.power = Some(types);
    chars.toughness = Some(types + 1);
}

/// A characteristic-defining ability (`own`), so it applies in every zone the card is in.
pub const SIZE: StaticDef = characteristic_defining(Layer::PtDefine, apply, "This creature's power is equal to the number of card types among cards in all graveyards and its toughness is equal to that number plus 1.").lost_pt(0, 1);
