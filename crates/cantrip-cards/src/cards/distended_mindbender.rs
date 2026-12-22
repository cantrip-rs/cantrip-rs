use cantrip_api::*;
use cantrip_mechanics::{emerge, hand::choose_from_revealed_hand_of_kind, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// A nonland card with mana value 3 or less: the first of the two cards the ability takes.
fn nonland_with_mana_value_at_most_three(q: &dyn Query, c: ObjectId) -> bool {
    !q.chars(c).is(CardType::Land) && q.mana_value(c) <= 3
}

/// A card with mana value 4 or greater: the second of the two cards. A land has mana value 0, so it is never one.
fn card_with_mana_value_at_least_four(q: &dyn Query, c: ObjectId) -> bool {
    q.mana_value(c) >= 4
}

/// "Target opponent reveals their hand. You choose from it a nonland card with mana value 3 or less and a card with mana
/// value 4 or greater. That player discards those cards." The two choices can never be the same card, since no card has
/// both mana values, so they are asked one after the other and discarded together. Asked even when nothing is eligible:
/// looking at the hand is part of the ability.
fn reveal_and_discard_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.target(0).player() else { return Ok(()) };
    let mut discarded = choose_from_revealed_hand_of_kind(
        g,
        item,
        opponent,
        Purpose::TakeFromHand,
        "nonland card with mana value 3 or less",
        nonland_with_mana_value_at_most_three,
    )?;
    discarded.extend(choose_from_revealed_hand_of_kind(
        g,
        item,
        opponent,
        Purpose::TakeFromHand,
        "card with mana value 4 or greater",
        card_with_mana_value_at_least_four,
    )?);
    g.discard_revealed(&discarded);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{5}{B}{B}"), targets::filters::creature, "Emerge {5}{B}{B}")],
    abilities: &[triggered(CAST_THIS_SPELL, reveal_and_discard_two, "When you cast this spell, target opponent reveals their hand. You choose from it a nonland card with mana value 3 or less and a card with mana value 4 or greater. That player discards those cards.").targets(&[targets::OPPONENT])],
    ..oracle::DISTENDED_MINDBENDER
};
