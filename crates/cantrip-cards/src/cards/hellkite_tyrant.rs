use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, triggers};
use cantrip_oracle as oracle;

/// "Gain control of all artifacts that player controls." (CR 613.1b, 611.2a, 611.2c): "that player" is the player the
/// Tyrant dealt combat damage to (the trigger's subject), and the artifacts are the ones they control as the ability
/// resolves, artifact creatures and artifact lands among them. One instruction, so one control effect begins on all of
/// them at once; it states no duration, so it lasts after the Tyrant has left the battlefield.
fn take_their_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(that_player) = item.subject else { return Ok(()) };
    let artifacts: Vec<ObjectId> = g.permanents_of(that_player).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    instruction(g, |g| {
        for &artifact in &artifacts {
            g.gain_control(item.object, artifact, item.controller, Duration::Indefinite);
        }
    });
    Ok(())
}

/// "If you control twenty or more artifacts": the intervening "if" of the upkeep trigger, read as it would trigger and
/// again as it resolves (CR 603.4).
fn twenty_artifacts(q: &dyn Query, asker: &Asker) -> bool {
    artifacts_you_control(q, asker.controller) >= 20
}

/// "You win the game." (CR 104.2b).
fn win_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.win_game(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            take_their_artifacts,
            "Whenever this creature deals combat damage to a player, gain control of all artifacts that player controls.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            win_the_game,
            "At the beginning of your upkeep, if you control twenty or more artifacts, you win the game.",
        )
        .condition(twenty_artifacts),
    ],
    ..oracle::HELLKITE_TYRANT
};
