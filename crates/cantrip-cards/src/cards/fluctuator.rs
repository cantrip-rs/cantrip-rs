use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Cycling abilities you activate cost {2} less to activate." (CR 601.2f, 602.2b, 118.7a, 702.29a, 702.29e): every ability of
/// the class, typecycling too (`ActivatedDef::cycling`), and generic mana only; a life cost is untouched.
fn cycling_abilities_you_activate_cost_two_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(_, ability, _) = costed else { return CostDelta::NONE };
    if player == q.controller(source) && q.activated_ability(ability).is_some_and(|d| d.cycling) { CostDelta::less(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef { cost_changes: &[cycling_abilities_you_activate_cost_two_less], ..oracle::FLUCTUATOR };
