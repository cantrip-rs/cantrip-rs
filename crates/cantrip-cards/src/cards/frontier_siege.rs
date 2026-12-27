use cantrip_api::*;
use cantrip_mechanics::triggers::{creature_you_control_with_flying_enters, each_of_your_main_phases};
use cantrip_mechanics::{choose, effects, fight, targets};
use cantrip_oracle as oracle;

const KHANS: u8 = 0;
const DRAGONS: u8 = 1;

/// "As this enchantment enters, choose Khans or Dragons" (CR 614.12a, 607.2f).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "• Khans \u{2014} At the beginning of each of your main phases" (CR 505.1, 603.2): every main phase of the controller's turns,
/// only while Khans was chosen.
fn khans_main_phase(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(KHANS)).then(|| each_of_your_main_phases(q, me, event)).flatten()
}

/// "• Dragons \u{2014} Whenever a creature you control with flying enters" (CR 603.6a, 702.9), only while Dragons was chosen. The
/// anchor word has nothing to do with the creature type.
fn dragons_flier_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(DRAGONS)).then(|| creature_you_control_with_flying_enters(q, me, event)).flatten()
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Khans", "Dragons"],
    abilities: &[
        triggered(
            when_asked(EventMask::STEP_BEGAN, khans_main_phase),
            effects::add_mana_of_kind::<{ Mana::G as u8 }, 2>,
            "Khans \u{2014} At the beginning of each of your main phases, add {G}{G}.",
        )
        .produces_mana(),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, dragons_flier_enters),
            fight::may_have_that_creature_fight_first_target,
            "Dragons \u{2014} Whenever a creature you control with flying enters, you may have it fight target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
    ],
    ..oracle::FRONTIER_SIEGE
};
