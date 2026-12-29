use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Creature spells with flying you cast cost {1} less to cast." (CR 601.2f, 118.7a): flying as the spell has it
/// (CR 702.9a; the official ruling), not as the permanent would.
fn flying_creature_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if q.chars(spell).has(Keyword::Flying) => {
            cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 1)
        }
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_WITH_FLYING_ENTERS,
        effects::this_gets::<1, 1>,
        "Whenever another creature you control with flying enters, this creature gets +1/+1 until end of turn.",
    )],
    cost_changes: &[flying_creature_spells_cost_less],
    ..oracle::WATCHER_OF_THE_SPHERES
};
