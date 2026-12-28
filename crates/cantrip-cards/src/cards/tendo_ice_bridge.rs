use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This land enters with a charge counter on it." (CR 614.1c, 122.6); the counter is a cost of the second ability (CR 118.3).
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Charge as usize }>),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP.and(remove_counters(CounterKind::Charge, 1)), add_any_color(1), "{T}, Remove a charge counter from this land: Add one mana of any color."),
    ],
    ..oracle::TENDO_ICE_BRIDGE
};
