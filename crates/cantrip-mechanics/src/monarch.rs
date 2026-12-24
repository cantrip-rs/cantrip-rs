//! The monarch (CR 726), as cards ask about it. The designation, its two triggered abilities (CR 726.2) and what happens when the
//! monarch leaves the game (CR 726.4) are the core's; "you become the monarch" is `effects::become_monarch`.

use cantrip_api::*;

/// "If you're the monarch" or "while you're the monarch" (CR 726.1), "you" the ability's controller: an intervening "if" (CR 603.4)
/// as an ability's `condition`, or part of the trigger event itself as its `only_if`. Regal Behemoth, Throne Warden and Skyline
/// Despot print it. An effect's own "if you're the monarch" (the Courts) reads the player as it resolves instead (CR 608.2c).
pub fn you_are_the_monarch(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).monarch
}

/// "If there is no monarch" (CR 726.1, 726.4): nobody has become the monarch, or nobody left in the game could. An ability's `condition` (CR 603.4).
/// Crown of Gondor, M'Baku, Jabari Chieftain and The Spear of Bashenga print it.
pub fn there_is_no_monarch(q: &dyn Query, _: &Asker) -> bool {
    q.state().seats().all(|p| !q.state().player(p).monarch)
}

/// "Whenever you become the monarch" (CR 726.1): only a player who wasn't the monarch becomes it. Custodi Lich and
/// Starscream, Seeker Leader print it.
pub const YOU_BECOME_THE_MONARCH: Trigger = when_asked(EventMask::BECAME_MONARCH, you_become_the_monarch);

fn you_become_the_monarch(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameMonarch { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever an opponent becomes the monarch" (CR 726.1), about that opponent: "that player" and "they" read `item.subject`. Garland,
/// Royal Kidnapper and Knights of the Black Rose print it.
pub const AN_OPPONENT_BECOMES_THE_MONARCH: Trigger = when_asked(EventMask::BECAME_MONARCH, an_opponent_becomes_the_monarch);

fn an_opponent_becomes_the_monarch(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameMonarch { player } if q.state().opponents(me.controller).any(|o| o == *player) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Target player becomes the monarch" and "target opponent becomes the monarch" (CR 726.1, 608.2b): the player of the first
/// target slot, if still a legal target as the ability resolves. Denethor, Stone Seer, Garland, Royal Kidnapper and M'Baku, Jabari
/// Chieftain print it.
pub fn target_player_becomes_the_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.target_legal(item, 0)
        && let Some(player) = item.target(0).player()
    {
        g.become_monarch(player);
    }
    Ok(())
}
