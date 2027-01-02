use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Activated abilities cost {2} more to activate unless they're mana abilities." (CR 601.2f, 602.2b, 605.1a, 606.1): every
/// player's, loyalty abilities among them, and an ability of a player's own too; a special action is no activated ability
/// (CR 116.1).
fn tax(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Ability(_, ability, _) | Costed::PlayerAbility(_, ability, _)
            if q.activated_ability(ability).is_some_and(|def| !def.is_mana_ability()) =>
        {
            CostDelta::more(2)
        }
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef { cost_changes: &[tax], ..oracle::SUPPRESSION_FIELD };
