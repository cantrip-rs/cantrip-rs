use cantrip_api::*;
use cantrip_mechanics::{targets, triggers, undying};
use cantrip_oracle as oracle;

/// "When this creature enters from a graveyard, target opponent gains control of it" (CR 603.6a, 613.1b). The opponent controls
/// it for as long as it stays on the battlefield: a new object after it leaves (CR 400.7), so the effect ends with it.
fn opponent_gains_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, item.object, opponent, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS_FROM_A_GRAVEYARD, opponent_gains_control, "When this creature enters from a graveyard, target opponent gains control of it.")
            .targets(&[targets::OPPONENT]),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::TREACHEROUS_PIT_DWELLER
};
