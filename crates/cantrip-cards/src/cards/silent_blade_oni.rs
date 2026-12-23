use cantrip_api::*;
use cantrip_mechanics::{choose, ninjutsu, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Look at that player's hand. You may cast a spell from among those cards without paying its mana cost." (CR 701.20e, 608.2g,
/// 118.9): the ability's controller alone sees the hand and casts the spell, so a permanent spell enters under their control and
/// the card goes to its owner's graveyard (CR 400.3). A land is no spell, and a card that can't be cast is not offered.
fn look_and_may_cast_one_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.look_at(item.controller, &hand);
    choose::cast_up_to_free(g, item.controller, item.object, &hand, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu::ninjutsu(
            mana("{4}{U}{B}"),
            "Ninjutsu {4}{U}{B} ({4}{U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            look_and_may_cast_one_free,
            "Whenever this creature deals combat damage to a player, look at that player's hand. You may cast a spell from among those cards without paying its mana cost.",
        ),
    ],
    ..oracle::SILENT_BLADE_ONI
};
