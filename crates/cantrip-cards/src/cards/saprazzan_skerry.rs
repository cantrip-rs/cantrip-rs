use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // This land enters tapped with two depletion counters on it (CR 614.1d, 614.1c, 122.6).
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::Depletion as usize }, 2>),
    abilities: &[mana_ability(
        TAP.and(remove_counters(CounterKind::Depletion, 1)),
        mana::two_mana_and_sacrifice_if_no_depletion::<{ Mana::U as usize }>(),
        "{T}, Remove a depletion counter from this land: Add {U}{U}. If there are no depletion counters on this land, sacrifice it.",
    )],
    ..oracle::SAPRAZZAN_SKERRY
};
