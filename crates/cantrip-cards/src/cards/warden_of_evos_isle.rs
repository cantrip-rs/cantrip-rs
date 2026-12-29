use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "Creature spells with flying you cast cost {1} less to cast" (CR 601.2f): whether the spell has flying as it is on the
/// stack, not what it will have on the battlefield (the ruling).
fn creature_spells_with_flying_cost_1_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(id) if q.chars(id).keywords.has(Keyword::Flying) => {
            cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 1)
        }
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef { cost_changes: &[creature_spells_with_flying_cost_1_less], ..oracle::WARDEN_OF_EVOS_ISLE };
