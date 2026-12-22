use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
        cost("{7}, {T}").and(SACRIFICE_THIS),
        effects::destroy_first_target,
        "{7}, {T}, Sacrifice this artifact: Destroy target permanent.",
    ).targets(&[targets::PERMANENT]),
    ],
    ..oracle::UNSTABLE_OBELISK
};
