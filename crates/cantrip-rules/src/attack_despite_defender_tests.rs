//! "Can attack as though it didn't have defender" asked of each attack (CR 702.3b, 609.4, 508.1b-d): a permission may name
//! only some of what the creature could attack (Weathered Sentinels), and then the creature makes only those attacks, and a
//! requirement counts only those as attacks it is able to make.
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_api::Game as Rules;
use cantrip_state::{Frame, FrameKind};
const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);
fn every(_: &dyn Query, _: &Asker, _: ObjectId, _: Target) -> bool {
    true
}
fn only_them(_: &dyn Query, _: &Asker, _: ObjectId, at: Target) -> bool {
    at == Target::Player(THEM)
}
fn nobody(_: &dyn Query, _: &Asker, _: ObjectId, _: Target) -> bool {
    false
}
static PLAIN: CardDef = CardDef { name: "Defender permission plain enchantment", types: TypeSet::of(&[CardType::Enchantment]), ..CardDef::BLANK };
static EVERY: CardDef = CardDef { name: "Defender permission for every attack", attacks_despite_defender: &[every], ..PLAIN };
static ONLY: CardDef = CardDef { name: "Defender permission for one player", attacks_despite_defender: &[only_them], ..PLAIN };
static NOBODY: CardDef = CardDef { name: "Defender permission for nobody now", attacks_despite_defender: &[nobody], ..PLAIN };
static CREATURE: CardDef =
    CardDef { name: "Defender permission creature", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
static WALL: CardDef = CardDef { name: "Defender permission wall", keywords: Keywords::of(&[Keyword::Defender]), ..CREATURE };
static EAGER_WALL: CardDef = CardDef {
    name: "Defender permission wall that attacks each combat if able",
    statics: &[static_ability(Layer::Ability, |_, source, affected, _| source == affected, |_, _, c| c.must_attack += 1, "This creature attacks each combat if able.")],
    ..WALL
};
fn board() -> Game {
    let cards = Box::leak(Box::new(CardTable::new([&PLAIN, &EVERY, &ONLY, &NOBODY, &CREATURE, &WALL, &EAGER_WALL])));
    let filler = cards.id_of(&PLAIN);
    let mut g = Game::new(cards, &Setup { decks: vec![vec![filler; 20]; 3], shuffle: false, ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.frame_push(Frame::new(FrameKind::BeginStep));
    g.state.update_turn(|t| {
        t.number = 2;
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::DeclareAttackers);
    });
    g.state.update_player(YOU, |p| p.turn_began = 2);
    g
}
/// A permanent of `p`'s, controlled since before this turn began, so a creature is not summoning sick.
fn put(g: &mut Game, d: &'static CardDef, p: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(d), p, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.update_obj(id, |o| o.controlled_since = 1);
    g.state.see_statics();
    id
}
fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}
/// The declaration of attackers asked: the creatures offered and the attacks barred.
fn declaration(g: &mut Game) -> Option<(Vec<ObjectId>, AttackRules)> {
    g.run();
    match &g.pending().unwrap().kind {
        RequestKind::DeclareAttackers { eligible, requirements, .. } => Some((eligible.clone(), requirements.clone())),
        RequestKind::Priority { .. } => None,
        other => panic!("{other:?}"),
    }
}
#[test]
fn a_permission_naming_one_player_lets_a_creature_with_defender_attack_that_player_alone() {
    let mut g = board();
    put(&mut g, &ONLY, YOU);
    let wall = put(&mut g, &WALL, YOU);
    let (offered, rules) = declaration(&mut g).expect("the wall is offered");
    assert_eq!(offered, vec![wall]);
    assert!(!rules.bars(wall, Target::Player(THEM)));
    assert!(rules.bars(wall, Target::Player(THIRD)));
    assert_eq!(g.attackable_despite_defender(wall), (vec![Target::Player(THEM)], false));
    let r = g.pending().cloned().unwrap();
    assert!(g.answer(r.id, YOU, Answer::Attack(vec![(wall, Target::Player(THIRD))])).is_err());
    g.answer(r.id, YOU, Answer::Attack(vec![(wall, Target::Player(THEM))])).unwrap();
    g.run();
    assert!(g.state.attackers.iter().any(|a| a.id == wall && a.target == Target::Player(THEM)));
}
#[test]
fn a_permission_naming_nothing_it_could_attack_leaves_it_unable_to_attack() {
    let mut g = board();
    put(&mut g, &NOBODY, YOU);
    let wall = put(&mut g, &WALL, YOU);
    let creature = put(&mut g, &CREATURE, YOU);
    let (offered, _) = declaration(&mut g).expect("the creature without defender is offered");
    assert_eq!(offered, vec![creature]);
    assert_eq!(g.attackable_despite_defender(wall), (vec![], false));
}
#[test]
fn a_permission_for_every_attack_and_a_resolved_one_bar_nothing() {
    for resolved in [false, true] {
        let mut g = board();
        let source = put(&mut g, if resolved { &PLAIN } else { &EVERY }, YOU);
        let wall = put(&mut g, &WALL, YOU);
        if resolved {
            cx(&mut g).add_effect(source, wall, EffectKind::CanAttackDespiteDefender, Duration::EndOfTurn);
        }
        let (offered, rules) = declaration(&mut g).expect("the wall is offered");
        assert_eq!(offered, vec![wall], "resolved {resolved}");
        assert!(!rules.bars(wall, Target::Player(THEM)) && !rules.bars(wall, Target::Player(THIRD)), "resolved {resolved}");
        assert!(g.attackable_despite_defender(wall).1, "resolved {resolved}");
    }
}
#[test]
fn two_permissions_together_permit_what_either_does() {
    let mut g = board();
    put(&mut g, &NOBODY, YOU);
    put(&mut g, &ONLY, YOU);
    let wall = put(&mut g, &WALL, YOU);
    let (_, rules) = declaration(&mut g).expect("the wall is offered");
    assert!(!rules.bars(wall, Target::Player(THEM)) && rules.bars(wall, Target::Player(THIRD)));
}
#[test]
fn a_requirement_to_attack_counts_only_the_attacks_a_permission_names_as_able() {
    // Permitted to attack one player: attacking is able, so declaring nothing is refused (CR 508.1d), and the attack it may
    // make obeys the requirement.
    let mut g = board();
    put(&mut g, &ONLY, YOU);
    let wall = put(&mut g, &EAGER_WALL, YOU);
    declaration(&mut g).expect("the wall is offered");
    let r = g.pending().cloned().unwrap();
    assert!(g.answer(r.id, YOU, Answer::Attack(vec![])).is_err());
    assert!(g.answer(r.id, YOU, Answer::Attack(vec![(wall, Target::Player(THIRD))])).is_err());
    g.answer(r.id, YOU, Answer::Attack(vec![(wall, Target::Player(THEM))])).unwrap();
    g.run();
    assert!(g.state.attackers.iter().any(|a| a.id == wall));
    // Permitted to attack nobody: it can't attack, and the requirement asks nothing of it.
    let mut g = board();
    put(&mut g, &NOBODY, YOU);
    put(&mut g, &EAGER_WALL, YOU);
    let creature = put(&mut g, &CREATURE, YOU);
    assert_eq!(declaration(&mut g).expect("the creature is offered").0, vec![creature]);
    let r = g.pending().cloned().unwrap();
    g.answer(r.id, YOU, Answer::Attack(vec![])).unwrap();
}
#[test]
fn losing_the_sources_abilities_ends_a_permission() {
    let mut g = board();
    let source = put(&mut g, &ONLY, YOU);
    put(&mut g, &WALL, YOU);
    cx(&mut g).add_effect(source, source, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert!(declaration(&mut g).is_none());
}
