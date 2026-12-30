use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

const KHANS: u8 = 0;
const DRAGONS: u8 = 1;

/// "As this enchantment enters, choose Khans or Dragons" (CR 614.12a, 607.2f).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "• Khans \u{2014} At the beginning of combat on your turn" (CR 507.1, 603.2), only while Khans was chosen.
fn khans_your_combat(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(KHANS)).then(|| triggers::beginning_of_your_combat(q, me, event)).flatten()
}

/// "• Dragons \u{2014} At the beginning of combat on each opponent's turn" (CR 507.1, 603.2), only while Dragons was chosen; about the
/// opponent whose turn it is ("that player").
fn dragons_opponents_combat(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(DRAGONS)).then(|| triggers::each_opponents_beginning_of_combat(q, me, event)).flatten()
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Khans", "Dragons"],
    abilities: &[
        triggered(
            when_asked(EventMask::STEP_BEGAN, khans_your_combat),
            effects::two_plus_one_counters_on_target,
            "Khans \u{2014} At the beginning of combat on your turn, put two +1/+1 counters on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            when_asked(EventMask::STEP_BEGAN, dragons_opponents_combat),
            effects::tap_targets,
            "Dragons \u{2014} At the beginning of combat on each opponent's turn, tap target creature that player controls.",
        )
        .targets(&[target(targets::creature_that_player_controls)]),
    ],
    ..oracle::CITADEL_SIEGE
};
