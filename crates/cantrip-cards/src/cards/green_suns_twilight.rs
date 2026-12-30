use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, top_of_library};
use cantrip_oracle as oracle;

const ONTO_BATTLEFIELD: Question =
    Question::new("PutOntoBattlefield", "put the chosen cards onto the battlefield?", "If you don't, they go into your hand", "Battlefield", "Hand");

/// "Choose a creature card and/or a land card from among them": no "may", so one or both of what is there, never neither (CR 101.3,
/// 608.2c-d). The creature may be passed over only for a land card, which must then be taken; a card that is both (Dryad Arbor) is
/// one of the two.
fn a_creature_and_or_a_land(g: &mut dyn Game, you: PlayerId, source: ObjectId, purpose: Purpose, revealed: &[ObjectId]) -> Result<Vec<ObjectId>, Suspend> {
    let a_land_is_there = revealed.iter().any(|&card| g.chars(card).is(CardType::Land));
    let creature = if a_land_is_there { select::up_to(1) } else { select::exactly(1) };
    let mut chosen = choose::select(g, you, source, purpose, revealed.to_vec(), select::creature_cards(creature))?;
    let land = if chosen.is_empty() { select::exactly(1) } else { select::up_to(1) };
    let rest: Vec<ObjectId> = revealed.iter().copied().filter(|card| !chosen.contains(card)).collect();
    chosen.extend(choose::select(g, you, source, purpose, rest, select::land_cards(land))?);
    Ok(chosen)
}

/// "Reveal the top X plus one cards of your library. Choose a creature card and/or a land card from among them. Put those
/// cards into your hand and the rest on the bottom of your library in a random order. If X is 5 or more, instead put the
/// chosen cards onto the battlefield or into your hand and the rest on the bottom of your library in a random order."
/// (CR 701.20a, 608.2c-d, 401.4): with X of 5 or more both chosen cards go to the same place (the ruling), and those put onto
/// the battlefield enter together. An impossible option can't be chosen (CR 608.2d), so with a chosen card that can't enter the
/// battlefield (a creature card under Grafdigger's Cage) both go into the hand, unasked (the owner's ruling, 2026-12-29).
fn twilight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, item.x as usize + 1);
    g.reveal(you, &revealed);
    let purpose = if item.x >= 5 { Purpose::Choose } else { Purpose::PutIntoHand };
    let chosen = a_creature_and_or_a_land(g, you, item.object, purpose, &revealed)?;
    if !chosen.is_empty() {
        if item.x >= 5 && chosen.iter().all(|&card| g.could_enter(card, you)) && effects::ask_may(g, you, item.object, Purpose::Ask(&ONTO_BATTLEFIELD))? {
            g.put_all_onto_battlefield(&chosen.iter().map(|&card| (card, you)).collect::<Vec<_>>())?;
        } else {
            g.return_to_hand_revealed(&chosen);
        }
    }
    // "The rest" is what was not chosen.
    let rest: Vec<ObjectId> = revealed.into_iter().filter(|card| !chosen.contains(card)).collect();
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], twilight), ..oracle::GREEN_SUNS_TWILIGHT };
