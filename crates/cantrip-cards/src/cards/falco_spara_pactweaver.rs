use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Falco Spara enters with a shield counter on it" (CR 614.1c, 122.1c): the counter goes on as it enters.
/// "You may look at the top card of your library any time" (CR 401.5).
/// "You may cast spells from the top of your library by removing a counter from a creature you control in addition to paying
/// their other costs" (CR 601.2f, 118.3): an additional cost on each such cast, a counter of any kind taken from any creature
/// its controller controls, the spell itself any spell (CR 601.3).
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Shield as usize }>),
    play_rules: &[
        PlayRule::LookAtLibraryTop,
        PlayRule::LibraryTopSpellsFor(targets::filters::any, remove_counters_among(1, targets::filters::creature)),
    ],
    ..oracle::FALCO_SPARA_PACTWEAVER
};
