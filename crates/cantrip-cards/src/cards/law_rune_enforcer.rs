use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP),
        effects::tap_targets,
        "{1}, {T}: Tap target creature with mana value 2 or greater.",
    )
    .targets(&[target(targets::creature_with_mana_value_at_least::<2>)])],
    ..oracle::LAW_RUNE_ENFORCER
};
