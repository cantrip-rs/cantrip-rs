use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{3}{B}, {T}, Sacrifice a Human: Destroy target creature." (CR 602.2, 701.8, 701.21a): the Human sacrificed may be this creature
/// (it is a Human Cleric), and the target is any creature.
fn human(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Human))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}").and(TAP).and(sacrifice(1, human)),
        effects::destroy_first_target,
        "{3}{B}, {T}, Sacrifice a Human: Destroy target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SKIRSDAG_FLAYER
};
