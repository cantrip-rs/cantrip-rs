use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Flashback costs you pay cost {2} less. Flashback costs your opponents pay cost {2} more" (CR 601.2f, 118.7a, 702.34a): a spell being
/// cast for its flashback cost, wherever that flashback came from, and no other spell cast from a graveyard. The reduction takes
/// only generic mana (CR 118.7a) of the flashback cost itself (`CostDelta::less_of_keyword`: the owner's ruling, 2026-12-29), and a
/// cost with no mana in it gets {2} added.
fn flashback_costs(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if q.casting_for(spell, WayKind::Flashback) => {
            if player == q.controller(source) { CostDelta::less_of_keyword(2) } else { CostDelta::more(2) }
        }
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[flashback_costs],
    ..oracle::CATALYST_STONE
};
