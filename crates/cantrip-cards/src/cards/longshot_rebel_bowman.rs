use cantrip_api::*;
use cantrip_mechanics::{cost_reduction::noncreature_spells_you_cast, effects, triggers::NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Noncreature spells you cast cost {1} less to cast" (CR 601.2f, 118.7a).
fn noncreature_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    noncreature_spells_you_cast(q, source, player, costed, 1)
}

/// Reach is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    cost_changes: &[noncreature_spells_cost_less],
    abilities: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        effects::damage_each_opponent_n::<2>,
        "Whenever you cast a noncreature spell, Longshot deals 2 damage to each opponent.",
    )],
    ..oracle::LONGSHOT_REBEL_BOWMAN
};
