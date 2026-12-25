use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("LeyLineCounter", "put a +1/+1 counter on the target creature?", "", "Put a counter", "Don't");

/// "That player may put a +1/+1 counter on target creature" (CR 608.2d, 122.1): the player whose upkeep it is decides as the ability
/// resolves. The ability is still that of Ley Line's controller (CR 113.8).
fn that_player_may_put_a_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if effects::ask_may(g, player, item.object, Purpose::Ask(&ASK))? {
        effects::plus_one_counter_on_target(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_may_put_a_counter_on_target,
        "At the beginning of each player's upkeep, that player may put a +1/+1 counter on target creature of their choice.",
    )
    .targets(&[targets::CREATURE])
    .subject_chooses_targets()],
    ..oracle::LEY_LINE
};
