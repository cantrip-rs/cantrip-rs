use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[
        ability(cost("{T}"), effects::plus_one_counter_on_this, "{T}: Put a +1/+1 counter on Mikaeus."),
        ability(
            cost("{T}").and(remove_counters(CounterKind::PlusOne, 1)),
            effects::plus_one_counter_on_each_other_creature_you_control,
            "{T}, Remove a +1/+1 counter from Mikaeus: Put a +1/+1 counter on each other creature you control.",
        ),
    ],
    ..oracle::MIKAEUS_THE_LUNARCH
};
