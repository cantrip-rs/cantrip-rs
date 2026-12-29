use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is the total mana value of noncreature artifacts you control." (CR 601.2f,
/// 118.7a, 202.3): counted as the total cost is determined, over the permanents the caster controls; only the generic part is
/// reduced.
fn less_by_noncreature_artifacts(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let total: u32 = q
        .permanents_of(player)
        .into_iter()
        .filter(|&id| {
            let chars = q.chars(id);
            chars.is(CardType::Artifact) && !chars.is(CardType::Creature)
        })
        .map(|id| q.mana_value(id))
        .sum();
    CostDelta::less(total)
}

/// "Sacrifice two artifacts: Return this card from your graveyard to your hand." (CR 602.1, 701.21a): activated only while the
/// card is in the graveyard (CR 113.6m).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_by_noncreature_artifacts],
    abilities: &[ability(sacrifice(2, targets::filters::artifact), effects::return_this_to_hand, "Sacrifice two artifacts: Return this card from your graveyard to your hand.")
        .from(ZoneKind::Graveyard)],
    ..oracle::METALWORK_COLOSSUS
};
