use cantrip_api::*;
use cantrip_mechanics::{devoid, regenerate, statics};
use cantrip_oracle as oracle;

/// "Activate only if you control another colorless creature" (CR 602.5): asked as the ability is activated, not as it resolves.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[ability(
        cost("{1}{B}"),
        regenerate::this_effect,
        "{1}{B}: Regenerate this creature. Activate only if you control another colorless creature.",
    )
    .condition(statics::you_control_another_colorless_creature)],
    ..oracle::SKITTERSKIN
};
