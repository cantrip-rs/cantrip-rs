use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}").and(TAP).and(EXILE_THIS), effects::exile_first_target,
        "{5}, {T}, Exile this artifact: Exile target artifact, creature, or land. Activate only as a sorcery.")
        .targets(&[targets::ARTIFACT_CREATURE_OR_LAND])
        .sorcery_speed()],
    ..oracle::AMULET_OF_UNMAKING
};
