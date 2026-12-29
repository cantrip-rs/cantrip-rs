use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if it targets a legendary creature." (CR 601.2c, 601.2f, 118.7a): judged once the target
/// is announced, as the total cost is determined; generic mana only.
fn less_if_it_targets_a_legendary_creature(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let legendary = targets.iter().filter_map(|t| t.object()).any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Creature) && chars.supertypes.legendary
    });
    if legendary { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Destroy target creature. Surveil 2." (CR 701.8a, 701.25, 608.2c): one sentence, then the other.
fn destroy_then_surveil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    effects::surveil(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_then_surveil),
    own_cost_changes: &[less_if_it_targets_a_legendary_creature],
    ..oracle::PRICE_OF_FAME
};
