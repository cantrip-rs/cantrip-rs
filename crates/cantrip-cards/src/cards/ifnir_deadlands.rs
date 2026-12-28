use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP.and(life(1)), add(Mana::B), "{T}, Pay 1 life: Add {B}."),
        ability(
            cost("{2}{B}{B}, {T}").and(sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Desert) }>)),
            effects::put_counters_on_target::<{ CounterKind::MinusOne as usize }, 2>,
            "{2}{B}{B}, {T}, Sacrifice a Desert: Put two -1/-1 counters on target creature an opponent controls. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
        .sorcery_speed(),
    ],
    ..oracle::IFNIR_DEADLANDS
};
