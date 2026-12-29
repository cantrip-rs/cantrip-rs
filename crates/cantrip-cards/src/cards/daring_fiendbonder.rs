use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself,
        attacks_each_combat_if_able,
        "This creature attacks each combat if able.",
    )],
    abilities: &[ability(
        cost("{1}{B}").and(EXILE_THIS),
        effects::put_counters_on_target::<{ CounterKind::Indestructible as usize }, 1>,
        "{1}{B}, Exile this card from your graveyard: Put an indestructible counter on target creature. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE])
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::DARING_FIENDBONDER
};
