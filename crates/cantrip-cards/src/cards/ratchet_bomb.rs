use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>, "{T}: Put a charge counter on this artifact."),
        ability(
            TAP.and(SACRIFICE_THIS),
            effects::destroy_each_nonland_permanent_with_mana_value_of_counters::<{ CounterKind::Charge as usize }>,
            "{T}, Sacrifice this artifact: Destroy each nonland permanent with mana value equal to the number of charge counters on this artifact.",
        ),
    ],
    ..oracle::RATCHET_BOMB
};
