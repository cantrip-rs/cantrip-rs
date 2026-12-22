use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(TAP), effects::untap_targets, "{1}, {T}: Untap target land.").targets(&[targets::LAND]),
        ability(
            cost("{1}").and(TAP).and(EXERT),
            effects::untap_targets,
            "{1}, {T}, Exert this creature: Untap two target lands. (An exerted creature won't untap during your next untap step.)",
        )
        .targets(&[targets::LAND.between(2, 2)]),
    ],
    ..oracle::HOPE_TENDER
};
