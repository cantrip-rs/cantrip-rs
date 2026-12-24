use cantrip_api::select::{largest_distinct, set_part, Choice, LargestFn, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{copy, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Instant or sorcery card from [a] graveyard" (CR 115.1): of any player's.
fn instant_or_sorcery_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if instant_or_sorcery_in_a_graveyard(q, id))
}

fn instant_or_sorcery_in_a_graveyard(q: &dyn Query, id: ObjectId) -> bool {
    let chars = q.chars(id);
    q.obj(id).zone.is(ZoneKind::Graveyard) && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery))
}

/// "For each graveyard with an instant or sorcery card in it" (CR 603.3d, 601.2c): how many there are as the ability is put on the stack.
fn graveyards_with_one(q: &dyn Query, _: &Asker) -> u32 {
    let has_one = |&player: &PlayerId| q.state().graveyard_cards(player).any(|card| instant_or_sorcery_in_a_graveyard(q, card));
    count_u32(q.state().seats().filter(has_one).count())
}

/// "Target ... card from that graveyard" (CR 115.1, 400.3): one from each graveyard, so no two of the cards have the same owner.
fn different_graveyards(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let chosen: Vec<PlayerId> = choice.selected.iter().map(|&c| q.obj(c).owner).collect();
    let complete = chosen.iter().enumerate().all(|(i, p)| !chosen[..i].contains(p));
    let addable = Bits::of(choice.candidates.len(), |i| !chosen.contains(&q.obj(choice.candidates[i]).owner));
    Verdict { complete, addable }
}

/// A largest set the rule allows: the first card of each graveyard.
fn largest_of_different_graveyards(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    largest_distinct(choice, |c| q.obj(c).owner)
}

const ONE_FROM_EACH: Part = set_part(&(different_graveyards as SelectFn), &(largest_of_different_graveyards as LargestFn), 0, "one from each graveyard");

/// "If two or more cards are exiled this way, choose one of them at random and copy it. You may cast the copy without paying its mana cost"
/// (CR 608.2b-c, 707.12): the cards still legal are exiled together, and only what really reached exile counts.
fn exile_and_copy_one_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = targets::legal_objects(g, item);
    let mut exiled = g.exile_all(&cards);
    exiled.retain(|&card| g.obj(card).zone.is(ZoneKind::Exile));
    if exiled.len() < 2 {
        return Ok(());
    }
    let Some(card) = library::random_of(g, &exiled) else { return Ok(()) };
    copy::may_cast_a_copy_without_paying(g, item.controller, card)
}

/// Flash is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_and_copy_one_at_random,
        "When this creature enters, for each graveyard with an instant or sorcery card in it, exile target instant or sorcery card from that graveyard. If two or more cards are exiled this way, choose one of them at random and copy it. You may cast the copy without paying its mana cost.",
    )
    .targets(&[target(instant_or_sorcery_card_in_a_graveyard).counted().together(ONE_FROM_EACH)])
    .counted_by(graveyards_with_one)],
    ..oracle::MYSTERIOUS_STRANGER
};
