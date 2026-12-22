use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "When Dark Depths has no ice counters on it": a state trigger (CR 603.8), true of Dark Depths on the battlefield. It
/// triggers once and not again while it is on the stack (the ruling).
fn no_ice(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Ice) == 0
}

pub static CARD: CardDef = CardDef {
    // "Dark Depths enters with ten ice counters on it" (CR 614.1c, 122.6): a replacement of how it enters, so a permanent
    // entering as a copy of it has it too (CR 707.9a: Vesuva), and one that becomes a copy of it on the battlefield does not
    // (Thespian's Stage's ruling).
    enters: Some(effects::enters_with_counters::<{ CounterKind::Ice as usize }, 10>),
    abilities: &[
        // The removal is the effect, not a cost: with none on it, nothing happens.
        ability(cost("{3}"), effects::remove_a_counter_from_this::<{ CounterKind::Ice as usize }>, "{3}: Remove an ice counter from Dark Depths."),
        state_triggered(no_ice, tokens::sacrifice_this_for_marit_lage, "When Dark Depths has no ice counters on it, sacrifice it. If you do, create Marit Lage, a legendary 20/20 black Avatar creature token with flying and indestructible."),
    ],
    ..oracle::DARK_DEPTHS
};

pub static EXTRA: &[&CardDef] = &[&tokens::MARIT_LAGE];
