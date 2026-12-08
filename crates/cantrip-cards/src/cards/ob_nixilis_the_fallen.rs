use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const DRAIN: Question = Question::new("LoseLife", "have the target player lose 3 life?", "Chosen as Ob Nixilis's ability resolves", "Lose 3 life", "Don't");

/// "You may have target player lose 3 life. If you do, put three +1/+1 counters on Ob Nixilis." (CR 608.2d, 119.3, 122.1): asked
/// as the ability resolves, the target chosen when it was put on the stack either way. "If you do" checks that the player chose
/// to, regardless of what events actually occurred (CR 118.12): the counters go on even if a static ability stops the life loss
/// (Platinum Emperion), and only on Ob Nixilis if it is still on the battlefield
/// (`three_plus_one_counters_on_this`: a card that has left is a new object, CR 400.7). An ability whose only target is illegal does
/// not resolve at all (CR 608.2b).
fn drain_then_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DRAIN))? {
        return Ok(());
    }
    g.lose_life_together(&[(player, 3)]);
    effects::three_plus_one_counters_on_this(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        drain_then_grow,
        "Landfall \u{2014} Whenever a land you control enters, you may have target player lose 3 life. If you do, put three +1/+1 counters on this creature.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::OB_NIXILIS_THE_FALLEN
};
