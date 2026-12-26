use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Activate only if you had a creature enter the battlefield under your control this turn" (CR 602.5b, 603.6a): this one counts if it
/// entered this turn, and so does one that has since left or changed controllers.
fn a_creature_entered_under_your_control_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    history::creatures_entered_under_control_this_turn(q.history(), asker.controller) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::tap_targets,
        "{T}: Tap target creature. Activate only if you had a creature enter the battlefield under your control this turn.",
    )
    .targets(&[targets::CREATURE])
    .condition(a_creature_entered_under_your_control_this_turn)],
    ..oracle::ZHALFIRIN_DECOY
};
