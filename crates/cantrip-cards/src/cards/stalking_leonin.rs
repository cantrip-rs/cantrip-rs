use cantrip_api::*;
use cantrip_mechanics::{choose, players, targets, triggers};
use cantrip_oracle as oracle;

/// "Secretly choose an opponent" (CR 608.2d, 607.2d): chosen as the ability resolves by its controller, who alone is shown the choice
/// until it is revealed as a cost. A Stalking Leonin that has left by then remembers nothing.
fn secretly_choose_an_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).collect();
    let chosen = players::unannounced(g, |g| choose::player(g, item.controller, item.object, opponents, "is the chosen player", 0))?;
    if let Some(chosen) = chosen {
        let by = g.linked(item);
        g.remember_secret_player(by, chosen, item.controller);
    }
    Ok(())
}

/// "Target creature that's attacking you" (CR 115.1, 508.1b): one attacking a planeswalker or a battle isn't attacking you.
fn creature_attacking_you(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.state().attackers.iter().any(|a| a.id == id && a.target == Target::Player(asker.controller)))
}

/// "Exile target creature that's attacking you if it's controlled by the chosen player" (CR 608.2c, 608.2h): any creature attacking you
/// may be the target, and whose it is is asked as this resolves, against the player revealed as the cost was paid.
fn exile_if_the_chosen_players(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(chosen)) = (targets::object(g, item, 0), item.revealed_player()) else { return Ok(()) };
    if g.controller(creature) == chosen {
        g.exile_all(&[creature]);
    }
    Ok(())
}

/// The player is chosen as the first ability resolves, known to Stalking Leonin's controller alone (CR 607.2d); until then, and if nobody
/// was chosen, there is nobody to reveal and the second can't be activated (CR 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, secretly_choose_an_opponent, "When this creature enters, secretly choose an opponent."),
        ability(
            REVEAL_SECRET_PLAYER,
            exile_if_the_chosen_players,
            "Reveal the player you chose: Exile target creature that's attacking you if it's controlled by the chosen player. Activate only once.",
        )
        .targets(&[target(creature_attacking_you)])
        .once(),
    ],
    ..oracle::STALKING_LEONIN
};
