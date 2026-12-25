use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

/// "If a source you control would deal noncombat damage to a creature an opponent controls" (CR 614.1, 120.3): the shared
/// replacement for noncombat damage a source you control deals to an opponent or their permanent, narrowed to a creature
/// (a planeswalker or a player is dealt its damage as usual).
fn noncombat_damage_to_an_opponents_creature(q: &dyn Query, asker: &Asker, p: &Proposal) -> bool {
    let Proposal::Damage(d) = p else { return false };
    replacements::noncombat_damage_you_deal_to_an_opponent_or_their_permanent(q, asker, p)
        && d.target.object().is_some_and(|id| q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

/// "... put that many -1/-1 counters on that creature instead" (CR 614.1a, 614.6), in place of the damage and by the replacement
/// effect's controller (CR 609.1): as many -1/-1 counters as the damage was, on each creature. Those of several sources
/// that would deal one creature damage at once are one placement (`Together::PutCounters`), as Vizier of Remedies' ruling has
/// several sources with wither put them.
fn put_minus_one_counters(_: &mut dyn Game, _: &Asker, damage: &[Replaced]) -> Vec<Together> {
    damage
        .iter()
        .filter_map(|r| {
            let Proposal::Damage(d) = r.before else { return None };
            Some(Together::PutCounters { on: d.target.object()?, kind: CounterKind::MinusOne, count: d.amount })
        })
        .collect()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggers::PROWESS],
    replacements: &[replacement(
        ReplacementKind::Damage,
        noncombat_damage_to_an_opponents_creature,
        replacements::damage_is_not_dealt,
        "puts that many -1/-1 counters on that creature instead",
    )
    .then(put_minus_one_counters)],
    ..oracle::SOUL_SCAR_MAGE
};
