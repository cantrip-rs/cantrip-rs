use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const MAKE_THEM_LOSE: Question =
    Question::new("LoseLife", "have that player lose 1 life?", "", "They lose 1 life", "Don't").amount(1);

/// "You may have that player lose 1 life." (CR 608.2d, 119.3): the entering creature's controller as it entered, asked of
/// the Priest's controller as this resolves.
fn may_have_that_player_lose_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAKE_THEM_LOSE))? {
        g.lose_life(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS, effects::may_gain_1_life, "Whenever another creature you control enters, you may gain 1 life."),
        triggered(
            triggers::OPPONENTS_CREATURE_ENTERS,
            may_have_that_player_lose_1,
            "Whenever a creature an opponent controls enters, you may have that player lose 1 life.",
        ),
    ],
    ..oracle::SUTURE_PRIEST
};
