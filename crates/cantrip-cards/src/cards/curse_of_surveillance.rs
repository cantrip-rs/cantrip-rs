use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "Any number of target players other than that player" (CR 115.1d, 603.3d): none of them the player this Aura is attached to.
fn other_than_enchanted_player(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Player(p) if q.obj(asker.source).attached_player != Some(p))
}

/// "Each draw cards equal to the number of Curses attached to that player" (CR 121.2, 608.2h): counted once, as the ability resolves,
/// and drawn in turn order (CR 101.4) by the players who are still legal targets (CR 608.2b).
fn targets_draw_for_each_curse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(enchanted) = item.subject.player() else { return Ok(()) };
    let curses = attach::curses_attached_to(g, enchanted).len() as u32;
    let chosen = targets::legal_players(g, item);
    let drawing: Vec<PlayerId> = g.state().apnap().filter(|p| chosen.contains(p)).collect();
    for player in drawing {
        g.draw(player, curses);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        targets_draw_for_each_curse,
        "At the beginning of enchanted player's upkeep, any number of target players other than that player each draw cards equal to the number of Curses attached to that player.",
    )
    .targets(&[target(other_than_enchanted_player).between(0, TargetSpec::ANY_NUMBER).labelled("Players who each draw")])],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_SURVEILLANCE
};
