use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create a 3/3 colorless Phyrexian Golem artifact creature token" (CR 111.1). The {4}, {T}, and oil counter removal are paid as
/// the ability is activated (CR 602.2b); this runs on resolution.
fn create_a_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_GOLEM, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This artifact enters with three oil counters on it" (CR 614.1c).
    enters: Some(effects::enters_with_counters::<{ CounterKind::Oil as usize }, 3>),
    abilities: &[ability(
        cost("{4}, {T}").and(remove_counters(CounterKind::Oil, 1)),
        create_a_golem,
        "{4}, {T}, Remove an oil counter from this artifact: Create a 3/3 colorless Phyrexian Golem artifact creature token. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::INCUBATION_SAC
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
