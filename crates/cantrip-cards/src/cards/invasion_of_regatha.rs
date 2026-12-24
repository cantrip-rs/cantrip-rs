use cantrip_api::*;
use cantrip_mechanics::{replacements, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target battle or opponent" (CR 115.1, 310.1): an opponent, or a battle on the battlefield other than this Siege.
fn another_battle_or_opponent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    match t {
        Target::Player(p) => p != asker.controller,
        Target::Object(id) => id != asker.source && q.is_on_battlefield(id) && q.chars(id).is(CardType::Battle),
        _ => false,
    }
}

/// "It deals 4 damage to another target battle or opponent and 1 damage to up to one target creature." (CR 120.3, 608.2c): one
/// instruction, dealt together, each part only to a target that is still legal (CR 608.2b).
fn four_and_one_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let damage: Vec<(ObjectId, Target, u32)> = [4, 1]
        .into_iter()
        .enumerate()
        .filter(|&(slot, _)| g.target_legal(item, slot))
        .map(|(slot, amount)| (item.object, item.target(slot), amount))
        .collect();
    g.damage_together(&damage);
    Ok(())
}

/// "A noncreature source you control would deal damage to a creature, battle, or opponent" (CR 614.1a, 609.7): the source as it
/// is as it deals the damage; a creature or battle whoever controls it.
fn noncreature_source_to_creature_battle_or_opponent(q: &dyn Query, asker: &Asker, p: &Proposal) -> bool {
    let Proposal::Damage(d) = p else { return false };
    q.controller(d.source) == asker.controller
        && !q.chars(d.source).is(CardType::Creature)
        && match d.target {
            Target::Player(player) => q.state().opponents(asker.controller).any(|o| o == player),
            recipient => recipient.object().is_some_and(|id| q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Battle)),
        }
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggers::PROWESS],
    replacements: &[replacement(
        ReplacementKind::Damage,
        noncreature_source_to_creature_battle_or_opponent,
        replacements::plus::<2>,
        "If a noncreature source you control would deal damage to a creature, battle, or opponent, it deals that much damage plus 2 instead.",
    )],
    ..oracle::DISCIPLES_OF_THE_INFERNO
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        four_and_one_damage,
        "When this Siege enters, it deals 4 damage to another target battle or opponent and 1 damage to up to one target creature.",
    )
    .targets(&[target(another_battle_or_opponent), targets::CREATURE.between(0, 1)])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_REGATHA
};
