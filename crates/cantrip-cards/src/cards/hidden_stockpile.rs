use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{effects, history, targets, tokens};
use cantrip_oracle as oracle;

/// "Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, create a 1/1
/// colorless Servo artifact creature token." The condition is an intervening-if (CR 603.4), so it is checked as the step begins and
/// again on resolution; the token is made by the shared `tokens::create_a_servo` (CR 111.1).
///
/// "{1}, Sacrifice a creature: Scry 1." The sacrifice is part of the cost (CR 602.2b, 701.21a), so the creature is gone before the
/// ability can be responded to; Scry 1 is the keyword action (CR 701.22a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_END_STEP,
            tokens::create_a_servo,
            "Revolt \u{2014} At the beginning of your end step, if a permanent left the battlefield under your control this turn, create a 1/1 colorless Servo artifact creature token.",
        )
        .condition(history::disappear),
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::creature)),
            |g, item| effects::scry(g, item, 1),
            "{1}, Sacrifice a creature: Scry 1.",
        ),
    ],
    ..oracle::HIDDEN_STOCKPILE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];
