use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "You may cast your commander from the command zone without paying its mana cost. (You still pay any additional costs.)"
/// (CR 903.3, 903.8, 608.2g, 118.9): each commander this ability's controller owns that is in the command zone as the ability
/// resolves may be offered, one of two chosen, and at most one is cast. The commander tax is an additional cost and is paid
/// (the ruling); a commander that is elsewhere, another player's, or merely controlled is not offered.
fn may_cast_your_commander_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let commanders: Vec<ObjectId> = g
        .state()
        .zone(Zone::COMMAND)
        .iter()
        .copied()
        .filter(|&card| g.obj(card).commander && g.obj(card).owner == you)
        .collect();
    choose::cast_up_to_free(g, you, item.object, &commanders, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        may_cast_your_commander_free,
        "Whenever this creature deals combat damage to a player, you may cast your commander from the command zone without paying its mana cost. (You still pay any additional costs.)",
    )],
    ..oracle::GEODE_GOLEM
};
