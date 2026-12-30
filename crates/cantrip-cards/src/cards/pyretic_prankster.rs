use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, each opponent sacrifices an artifact or creature of their choice." (CR 701.21a, 101.4) The
/// back face's death trigger: each opponent picks one artifact or creature they control to sacrifice.
fn each_opponent_sacrifices_an_artifact_or_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| {
        q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Creature)
    })
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        each_opponent_sacrifices_an_artifact_or_creature,
        "When this creature dies, each opponent sacrifices an artifact or creature of their choice.",
    )],
    ..oracle::GLISTENING_GOREMONGER
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{B/P}"), effects::transform_self, "{3}{B/P}: Transform this creature. Activate only as a sorcery.")
        .sorcery_speed()],
    back: Some(&BACK),
    ..oracle::PYRETIC_PRANKSTER
};
