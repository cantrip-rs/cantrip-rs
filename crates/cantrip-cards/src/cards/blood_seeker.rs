use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::OPPONENTS_CREATURE_ENTERS;
use cantrip_oracle as oracle;

const DRAIN: Question = Question::new("BloodSeeker", "have that player lose 1 life?", "", "Lose 1 life", "Don't");

/// "You may have that player lose 1 life" (CR 119.3, 608.2d): the player who controlled the creature as it entered, the
/// trigger's subject.
fn you_may_have_that_player_lose_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DRAIN))? {
        g.lose_life(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        OPPONENTS_CREATURE_ENTERS,
        you_may_have_that_player_lose_1_life,
        "Whenever a creature an opponent controls enters, you may have that player lose 1 life.",
    )],
    ..oracle::BLOOD_SEEKER
};
