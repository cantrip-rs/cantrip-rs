use cantrip_api::*;
use cantrip_mechanics::manifest;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}, {T}").and(sacrifice(1, filters::another_creature)),
        manifest::controller_manifests,
        "{1}{B}, {T}, Sacrifice another creature: Manifest the top card of your library.",
    )],
    ..oracle::QARSI_HIGH_PRIEST
};
