use cantrip_api::*;
use cantrip_mechanics::{choose, history, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "A card of that type" (CR 205.2a), the type given by its place in `CardType::ALL`.
fn is_of_the_type(q: &dyn Query, choice: &Choice, place: u32) -> Verdict {
    let wanted = CardType::ALL.get(place as usize).copied();
    Verdict::each(choice, |card| wanted.is_some_and(|t| q.chars(card).is(t)))
}

/// "Reveal the top five cards of your library. For each card type among noncreature spells you've cast this turn, you may put a
/// card of that type from among the revealed cards into your hand. Put the rest on the bottom of your library in a random order."
/// (CR 205.2a, 701.20a, 401.4, 608.2d): the types are those of the noncreature spells as they were cast, each type asked once, in
/// the order of the card types; a type no such spell had is not asked. A card with several types can be taken for one of them only.
fn reveal_five_and_take_by_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let types = g
        .history()
        .casts_by(you)
        .filter(|cast| !cast.types.has(CardType::Creature))
        .fold(TypeSet::NONE, |all, cast| cast.types.iter().fold(all, |all, t| all.with(t)));
    let looked = top_of_library(g, you, 5);
    if looked.is_empty() {
        return Ok(());
    }
    g.reveal(you, &looked);

    let mut taken: Vec<ObjectId> = Vec::new();
    for (place, t) in CardType::ALL.into_iter().enumerate().filter(|&(_, t)| types.has(t)) {
        let left: Vec<ObjectId> = looked.iter().copied().filter(|card| !taken.contains(card)).collect();
        if left.iter().any(|&card| g.chars(card).is(t)) {
            let rule = select::Selection::new(select::up_to(1)).with(select::part(&(is_of_the_type as SelectFn), place as u32, ""));
            taken.extend(choose::select(g, you, item.object, Purpose::PutIntoHand, left, rule)?);
        }
    }

    // What goes to hand leaves first; the rest stay in the library, rearranged at the bottom.
    g.return_to_hand_revealed(&taken);
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        reveal_five_and_take_by_type,
        "At the beginning of your end step, if you've cast a noncreature spell this turn, reveal the top five cards of your library. For each card type among noncreature spells you've cast this turn, you may put a card of that type from among the revealed cards into your hand. Put the rest on the bottom of your library in a random order.",
    )
    .condition(history::you_cast_a_noncreature_spell_this_turn)],
    ..oracle::HURKYL_MASTER_WIZARD
};
