use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{4}, {T}"), effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>, "{4}, {T}: Put a charge counter on this artifact."),
        ability(
            TAP.and(remove_counters(CounterKind::Charge, 3)),
            effects::take_an_extra_turn,
            "{T}, Remove three charge counters from this artifact: Take an extra turn after this one.",
        ),
    ],
    ..oracle::MAGISTRATES_SCEPTER
};
