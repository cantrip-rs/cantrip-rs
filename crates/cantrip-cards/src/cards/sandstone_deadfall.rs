use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_oracle as oracle;

/// "Two lands" beside "this artifact" (CR 118.3): a Deadfall that is a land itself is sacrificed as this artifact, not as one of them.
fn land_besides_this(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && filters::land(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP.and(SACRIFICE_THIS.along_with(sacrifice(2, land_besides_this))),
            effects::destroy_first_target,
            "{T}, Sacrifice two lands and this artifact: Destroy target attacking creature.",
        )
        .targets(&[targets::ATTACKING_CREATURE]),
    ],
    ..oracle::SANDSTONE_DEADFALL
};
