use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "At end of combat, tap all creatures that blocked this creature this turn. They don't untap during their controller's next
/// untap step" (CR 511.2, 701.26a, 502.3): read from this turn's blocks, so one removed from combat still counts, and so does
/// one already tapped. They are tapped together, then each is held through the next untap step of whoever controls it then.
fn tap_blockers_and_they_dont_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blockers = history::creatures_that_blocked_this_turn(g, item.object);
    g.tap_together(&blockers);
    instruction(g, |g| {
        for &blocker in &blockers {
            g.add_effect(item.object, blocker, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever this creature attacks, it gets +0/+2 until end of turn." (CR 613.4c)
        triggered(triggers::THIS_ATTACKS, effects::pump_self::<0, 2>, "Whenever this creature attacks, it gets +0/+2 until end of turn."),
        triggered(
            triggers::END_OF_COMBAT,
            tap_blockers_and_they_dont_untap,
            "At end of combat, tap all creatures that blocked this creature this turn. They don't untap during their controller's next untap step.",
        ),
    ],
    ..oracle::JOVENS_FERRETS
};
