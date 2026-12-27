use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This artifact enters with three oil counters on it" (CR 614.1c).
    enters: Some(effects::enters_with_counters::<{ CounterKind::Oil as usize }, 3>),
    abilities: &[ability(
        cost("{4}, {T}").and(remove_counters(CounterKind::Oil, 1)),
        tokens::create_phyrexian_golems::<1>,
        "{4}, {T}, Remove an oil counter from this artifact: Create a 3/3 colorless Phyrexian Golem artifact creature token. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::INCUBATION_SAC
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
