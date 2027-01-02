use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "Another enchantment" for the cost's sacrifice (CR 701.21a): an enchantment other than the Behemoth, itself an enchantment
/// creature; the cost offers only the paying player's own permanents.
fn another_enchantment(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && filters::enchantment(q, asker, id)
}

/// "This spell costs {X} less to cast, where X is the total mana value of noncreature enchantments you control" (CR 601.2f, 118.7a,
/// 202.3): counted as the total cost is determined, over the enchantments the caster controls that are not creatures; only the
/// generic part of the cost is reduced. The Behemoth is itself a creature, so it never counts in its own reduction.
fn less_by_noncreature_enchantments(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let total: u32 = q
        .permanents_of(player)
        .into_iter()
        .filter(|&id| {
            let chars = q.chars(id);
            chars.is(CardType::Enchantment) && !chars.is(CardType::Creature)
        })
        .map(|id| q.mana_value(id))
        .sum();
    CostDelta::less(total)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_by_noncreature_enchantments],
    abilities: &[ability(
        cost("{1}{G}").and(sacrifice(1, another_enchantment)),
        effects::this_gains_indestructible,
        "{1}{G}, Sacrifice another enchantment: This creature gains indestructible until end of turn.",
    )],
    ..oracle::NYXBORN_BEHEMOTH
};
