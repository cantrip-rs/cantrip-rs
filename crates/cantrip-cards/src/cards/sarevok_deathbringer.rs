use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "If no permanents left the battlefield this turn" (CR 603.4): asked of the turn's moves, whoever controlled the permanent, a
/// token's included.
fn no_permanents_left(q: &dyn Query, _: &Asker) -> bool {
    q.history().select(EventQuery::kind(EventMask::ZONE_CHANGE).from(ZoneKind::Battlefield).this_turn()).next().is_none()
}

/// "That player loses X life, where X is Sarevok's power": read as the ability resolves (CR 608.2h). A power below 0
/// loses no life (CR 107.1b).
fn that_player_loses_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let x = targets::power_or_last_known(g, item.object);
    g.lose_life(player, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_END_STEP,
        that_player_loses_life,
        "At the beginning of each player's end step, if no permanents left the battlefield this turn, that player loses X life, where X is Sarevok's power.",
    )
    .condition(no_permanents_left)],
    ..oracle::SAREVOK_DEATHBRINGER
};
