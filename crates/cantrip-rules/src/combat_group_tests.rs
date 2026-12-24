//! Static group rules keep source context and full declaration membership.
use crate::{Cx, Game, Setup, static_rules};
use cantrip_api::{Game as Rules, *};
const A: PlayerId = PlayerId(0);
const B: PlayerId = PlayerId(1);
static CAP: CardDef = CardDef {
    name: "Combat cap fixture",
    combat_groups: &[CombatGroupRule { role: CombatRole::Attacker, about: None, at_least: 0, at_most: 2 }, CombatGroupRule { role: CombatRole::Blocker, about: None, at_least: 0, at_most: 2 }],
    ..CardDef::BLANK
};
/// "Enchanted creature can only attack alone" (Errantry), here about the creature that has it.
fn itself(_: &dyn Query, a: &Asker, id: ObjectId) -> bool {
    id == a.source
}
static ALONE: CardDef = CardDef {
    name: "Combat alone fixture",
    combat_groups: &[CombatGroupRule { role: CombatRole::Attacker, about: Some(itself), at_least: 0, at_most: 1 }],
    types: TypeSet::of(&[CardType::Creature]),
    ..CardDef::BLANK
};
/// "That player can't block with more than one creature this combat" (Mirri, Weatherlight Duelist).
static ONE_BLOCKER: CardDef = CardDef {
    name: "Combat one blocker fixture",
    lasting_rules: &[LastingRule {
        text: "That player can't block with more than one creature this combat.",
        rule: LastingRuleKind::AtMostOneBlocks,
        applies: |q, _, about, id| about == Target::Player(q.controller(id)),
    }],
    ..CardDef::BLANK
};
static BEAR: CardDef = CardDef { name: "Combat group bear", types: TypeSet::of(&[CardType::Creature]), ..CardDef::BLANK };
fn game() -> Game {
    let t = Box::leak(Box::new(CardTable::new([&CAP, &ALONE, &ONE_BLOCKER, &BEAR])));
    Game::new(t, &Setup { decks: vec![vec![], vec![]], ..Default::default() })
}
fn put(g: &mut Game, d: &'static CardDef, p: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(d), p, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}
fn cx(g: &mut Game) -> Cx<'_> {
    Cx {
        g,
        frame: usize::MAX,
        cursor: 0,
        mana_source: None,
        entering: None,
        lineage: vec![],
        damage: None,
        asked_at: None,
        doer: None,
        producing: None,
        reached: None,
    }
}
#[test]
fn global_groups_share_membership_and_disappear_with_the_static_source() {
    let mut g = game();
    let cap = put(&mut g, &CAP, B);
    let other = put(&mut g, &CAP, A);
    let ids: Vec<_> = (0..4).map(|_| put(&mut g, &BEAR, A)).collect();
    for role in [CombatRole::Attacker, CombatRole::Blocker] {
        let v = static_rules::combat_groups(&cx(&mut g), role, &ids);
        assert_eq!(v, [CombatGroup { subjects: ids.clone(), members: ids.clone(), at_least: 0, at_most: 2 }], "two of the same cap are one");
    }
    cx(&mut g).add_effect(cap, cap, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert_eq!(static_rules::combat_groups(&cx(&mut g), CombatRole::Attacker, &ids).len(), 1);
    cx(&mut g).add_effect(other, other, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert!(static_rules::combat_groups(&cx(&mut g), CombatRole::Attacker, &ids).is_empty());
}
#[test]
fn unused_definitions_do_not_create_declaration_constraints() {
    let mut g = game();
    let b = put(&mut g, &BEAR, A);
    assert!(static_rules::combat_groups(&cx(&mut g), CombatRole::Attacker, &[b]).is_empty());
}
#[test]
fn a_restriction_about_one_creature_binds_only_that_subject_and_counts_every_member() {
    let mut g = game();
    let alone = put(&mut g, &ALONE, A);
    let own = put(&mut g, &BEAR, A);
    let ids = [alone, own];
    let v = static_rules::combat_groups(&cx(&mut g), CombatRole::Attacker, &ids);
    assert_eq!(v, [CombatGroup { subjects: vec![alone], members: ids.to_vec(), at_least: 0, at_most: 1 }]);
    assert!(static_rules::combat_groups(&cx(&mut g), CombatRole::Attacker, &[own]).is_empty(), "no subject can attack");
    assert!(static_rules::combat_groups(&cx(&mut g), CombatRole::Blocker, &ids).is_empty());
}

/// CR 509.1b, 611.2c: the resolved rule lets at most one creature of the player it names block, one that arrived after it was
/// made counted; it limits no attack and no other player's blocks, and ends with its duration.
#[test]
fn a_resolved_rule_lets_at_most_one_creature_of_a_player_block() {
    let mut g = game();
    let source = put(&mut g, &ONE_BLOCKER, A);
    let mine = put(&mut g, &BEAR, A);
    let theirs = put(&mut g, &BEAR, B);
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&ONE_BLOCKER), index: 0, about: Target::Player(B), value: 0 };
    cx(&mut g).add_effect(source, source, kind, Duration::EndOfCombat);
    let later = put(&mut g, &BEAR, B);
    let ids = [mine, theirs, later];
    let v = static_rules::combat_groups(&cx(&mut g), CombatRole::Blocker, &ids);
    assert_eq!(v, [CombatGroup { subjects: vec![theirs, later], members: vec![theirs, later], at_least: 0, at_most: 1 }]);
    assert!(static_rules::combat_groups(&cx(&mut g), CombatRole::Attacker, &ids).is_empty());
    assert!(static_rules::combat_groups(&cx(&mut g), CombatRole::Blocker, &[mine]).is_empty());
}
