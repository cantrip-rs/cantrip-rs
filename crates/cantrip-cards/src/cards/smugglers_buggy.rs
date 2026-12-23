use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::hideaway;
use cantrip_mechanics::triggers::{DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, THIS_ENTERS};
use cantrip_oracle as oracle;

fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 4)
}

/// "You may cast the exiled card without paying its mana cost. If you do, return this Vehicle to its owner's hand" (CR 118.9,
/// 607.2a, 608.2g): cast, not played, so a land stays where it is. With several cards exiled each may be cast, in the order
/// chosen (CR 607.3), and one cast is enough for the return.
fn cast_exiled_then_return_vehicle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut left = g.exiled_with(g.linked(item));
    let mut cast = false;
    while !left.is_empty() {
        let next = choose::select(g, you, item.object, Purpose::CastFree, left.clone(), select::cards(select::exactly(1)))?;
        for card in next {
            left.retain(|&c| c != card);
            cast |= effects::may_cast_without_paying(g, you, card)?;
        }
    }
    if cast {
        g.return_to_hand(&[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, hide_a_card, "Hideaway 4 (When this artifact enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)"),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            cast_exiled_then_return_vehicle,
            "Whenever this Vehicle deals combat damage to a player, you may cast the exiled card without paying its mana cost. If you do, return this Vehicle to its owner's hand.",
        ),
        crew(2, "Crew 2"),
    ],
    ..oracle::SMUGGLERS_BUGGY
};
