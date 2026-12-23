use cantrip_api::*;
use cantrip_mechanics::hideaway_play::play_one;
use cantrip_mechanics::triggers::{a_card_is_exiled_with_this, DEALS_COMBAT_DAMAGE_TO_PLAYER, THIS_ENTERS};
use cantrip_mechanics::{choose, hideaway, select};
use cantrip_oracle as oracle;

/// "Hideaway 3" (CR 702.75a), one of its two instances.
fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 3)
}

const HIDEAWAY_3: AbilityDef = triggered(
    THIS_ENTERS,
    hide_a_card,
    "Hideaway 3, hideaway 3 (When this creature enters, look at the top three cards of your library, exile one face down, then put the rest on the bottom in a random order. Then do it again.)",
);

/// "You may play one of them without paying its mana cost" (CR 607.2a, 608.2g): with several cards exiled, the controller picks
/// one, whatever it is - the other players can't see them (CR 406.3) - and may play that one; the rest wait for another hit.
fn may_play_one_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = g.exiled_with(g.linked(item));
    let chosen = choose::select(g, you, item.object, Purpose::Play, exiled, select::cards(select::exactly(1)))?;
    match chosen.first() {
        Some(&card) => play_one(g, card, you),
        None => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        HIDEAWAY_3,
        HIDEAWAY_3,
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_play_one_of_them,
            "Whenever this creature deals combat damage to a player, if there are cards exiled with it, you may play one of them without paying its mana cost.",
        )
        .condition(a_card_is_exiled_with_this),
    ],
    ..oracle::EVERCOAT_URSINE
};
