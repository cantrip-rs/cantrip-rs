use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Activated abilities of creatures cost {1} less to activate. This effect can't reduce the mana in that cost to less than
/// one mana" (CR 601.2f, 602.2b, 118.7): of the generic mana only, together with every other change, a mana ability's cost
/// too. Every player's creatures on the battlefield; the ability of a creature card in another zone is not one of a
/// creature.
fn creature_abilities_cost_one_less(q: &dyn Query, _source: ObjectId, _player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Ability(permanent, ..) if q.is_on_battlefield(permanent) && q.chars(permanent).is(CardType::Creature) => CostDelta::less_to_one(1),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef { cost_changes: &[creature_abilities_cost_one_less], ..oracle::HEARTSTONE };
