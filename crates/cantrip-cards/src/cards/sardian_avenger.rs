use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// "The number of artifacts your opponents control": the artifact permanents on the battlefield whose controller is
/// an opponent of `player`, read as they are now (CR 608.2h).
fn artifacts_your_opponents_control(q: &dyn Query, player: PlayerId) -> i32 {
    q.state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) != player && q.chars(id).is(CardType::Artifact))
        .count() as i32
}

/// "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of artifacts your opponents control"
/// (CR 608.2h): X is counted on resolution.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = artifacts_your_opponents_control(g, item.controller);
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

/// "This creature deals 1 damage to that player" (CR 120.3): the player the trigger is about, the one whose artifact left.
fn deal_one_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.damage(item.object, Target::Player(player), 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            grow,
            "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of artifacts your opponents control.",
        ),
        triggered(
            triggers::AN_ARTIFACT_AN_OPPONENT_CONTROLS_IS_PUT_INTO_A_GRAVEYARD,
            deal_one_to_that_player,
            "Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this creature deals 1 damage to that player.",
        ),
    ],
    ..oracle::SARDIAN_AVENGER
};
