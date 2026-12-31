use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This land enters with a charge counter on it." (CR 614.1c)
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Charge as usize }>),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // "{X}{X}" is paid twice X (CR 107.3, the 2025-07-25 ruling).
        ability(cost("{X}{X}, {T}"), effects::x_counters_on_self::<{ CounterKind::Charge as usize }>, "{X}{X}, {T}: Put X charge counters on this land."),
        ability(
            cost("{3}, {T}").and(SACRIFICE_THIS),
            effects::destroy_each_nonland_permanent_with_mana_value_of_counters::<{ CounterKind::Charge as usize }>,
            "{3}, {T}, Sacrifice this land: Destroy each nonland permanent with mana value equal to the number of charge counters on this land.",
        ),
    ],
    ..oracle::BLAST_ZONE
};
