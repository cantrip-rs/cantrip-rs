use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Activated abilities of creatures you control cost {2} less to activate. This effect can't reduce the mana in that cost
/// to less than one mana" (CR 601.2f, 602.2b, 118.7): of the generic mana only, together with every other change, a mana
/// ability's cost too. Only a creature on the battlefield is one you control: a cycling cost isn't reduced (the ruling).
fn creature_abilities_cost_two_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match statics::permanent_whose_ability_you_activate(q, source, player, costed) {
        Some(creature) if q.chars(creature).is(CardType::Creature) => CostDelta::less_to_one(2),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef { cost_changes: &[creature_abilities_cost_two_less], ..oracle::TRAINING_GROUNDS };
