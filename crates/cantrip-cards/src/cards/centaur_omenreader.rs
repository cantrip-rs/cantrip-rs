use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "As long as this creature is tapped, creature spells you cast cost {2} less to cast." (CR 604.1, 601.2f): judged as each
/// spell is cast, while this creature is tapped; the reduction takes only the generic part (CR 118.7a).
fn creature_spells_cost_2_less_while_tapped(
    q: &dyn Query,
    source: ObjectId,
    player: PlayerId,
    costed: Costed,
    _: &[Target],
) -> CostDelta {
    if !q.obj(source).tapped {
        return CostDelta::NONE;
    }
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 2)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[creature_spells_cost_2_less_while_tapped],
    ..oracle::CENTAUR_OMENREADER
};
