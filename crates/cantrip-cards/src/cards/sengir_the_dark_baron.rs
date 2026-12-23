use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// `player`'s life total as this turn began: what it is now without what they have gained and lost since. Every change of a
/// life total is a gain or a loss (CR 119.3, 119.4, 119.5), so the history has each of them.
fn life_total_as_the_turn_began(q: &dyn Query, player: PlayerId) -> i32 {
    let (gained, lost) = (q.history().life_gained(player), q.history().life_lost(player));
    q.state().player(player).life + lost as i32 - gained as i32
}

/// "Whenever another player loses the game" (CR 603.10f), for any reason, a concession included. The life total this turn began
/// with is read as the ability triggers and carried by it, since the turn may end before it resolves; one below zero gives no
/// life (CR 107.1b).
fn another_player_loses(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::GameLost { player, .. } if *player != me.controller => {
            Some(Fired { subject: Target::Player(*player), data: [life_total_as_the_turn_began(q, *player).max(0) as u32, 0] })
        }
        _ => None,
    }
}

// Partner (CR 702.124) modifies deck construction and does nothing in play: which two cards may be a deck's commanders together
// is the deck rules', which read the Oracle text.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::ANOTHER_CREATURE_DIES, effects::two_plus_one_counters_on_this, "Whenever another creature dies, put two +1/+1 counters on Sengir."),
        triggered(
            when_asked(EventMask::GAME_OVER, another_player_loses),
            |g, item| effects::gain_life(g, item, item.data[0] as i32),
            "Whenever another player loses the game, you gain life equal to that player's life total as the turn began.",
        ),
    ],
    ..oracle::SENGIR_THE_DARK_BARON
};
