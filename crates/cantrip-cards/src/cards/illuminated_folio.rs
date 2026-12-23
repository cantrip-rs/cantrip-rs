use cantrip_api::*;
use cantrip_api::select::{set_part, Choice, LargestFn, Part, SelectFn, Verdict};
use cantrip_mechanics::{effects, reveal_cost::reveal_cards_together};
use cantrip_oracle as oracle;

/// "That share a color" (CR 105.2): some one color is a color of every card chosen. A colorless card has none, so it shares a color
/// with no card, itself included (the card's ruling: two colorless cards can't be revealed).
fn share_a_color(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let shared = |color: Color| choice.selected.iter().all(|&card| q.chars(card).colors.has(color));
    let complete = Color::ALL.into_iter().any(shared);
    let addable = Bits::of(choice.candidates.len(), |i| {
        q.chars(choice.candidates[i]).colors.iter().any(shared)
    });
    Verdict { complete, addable }
}

/// A largest set that shares a color: the cards of the color the most of them have.
fn largest_sharing_a_color(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    let of = |color: Color| choice.candidates.iter().copied().filter(|&card| q.chars(card).colors.has(color)).collect::<Vec<_>>();
    Color::ALL.into_iter().map(of).max_by_key(Vec::len).unwrap_or_default()
}

static SHARE_A_COLOR: Part = set_part(&(share_a_color as SelectFn), &(largest_sharing_a_color as LargestFn), 0, "that share a color");

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}").and(reveal_cards_together(2, &SHARE_A_COLOR)),
        |g, item| effects::draw(g, item, 1),
        "{1}, {T}, Reveal two cards from your hand that share a color: Draw a card.",
    )],
    ..oracle::ILLUMINATED_FOLIO
};
