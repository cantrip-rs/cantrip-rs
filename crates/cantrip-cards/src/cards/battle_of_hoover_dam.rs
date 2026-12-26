use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

const NCR: u8 = 0;
const LEGION: u8 = 1;

/// "As this enchantment enters, choose NCR or Legion" (CR 614.12a, 607.2f).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "• NCR — At the beginning of your end step" (CR 607.2f, 603.2): an ability this has only while NCR is chosen. One that has
/// triggered resolves whatever becomes of the enchantment.
fn your_end_step_while_ncr(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(NCR)).then(|| triggers::your_end_step(q, me, event)).flatten()
}

/// "• Legion — Whenever a creature you control dies" (CR 607.2f, 700.4): an ability this has only while Legion is chosen.
fn creature_you_control_dies_while_legion(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(LEGION)).then(|| triggers::creature_you_control_dies(q, me, event)).flatten()
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["NCR", "Legion"],
    abilities: &[
        triggered(
            when_asked(EventMask::STEP_BEGAN, your_end_step_while_ncr),
            effects::return_first_target_to_battlefield_with_counters::<{ CounterKind::Finality as usize }, 1>,
            "NCR \u{2014} At the beginning of your end step, return target creature card with mana value 3 or less from your graveyard to the battlefield with a finality counter on it.",
        )
        .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_you_control_dies_while_legion),
            effects::two_plus_one_counters_on_target,
            "Legion \u{2014} Whenever a creature you control dies, put two +1/+1 counters on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::BATTLE_OF_HOOVER_DAM
};
