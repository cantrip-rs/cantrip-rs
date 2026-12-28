//! CR 606.3, 611.2c: `EffectKind::LoyaltyTwice`, "you may activate the loyalty abilities of planeswalkers you control twice this
//! turn rather than only once" (Urza Assembles the Titans), and `EffectKind::ExtraLoyaltyActivation`, one more time for each
//! planeswalker you control (The Chain Veil), on test-only cards.
use super::*;
use crate::actions::priority_options;
use crate::activate::activate;
use crate::Game as RulesGame;
use cantrip_state::{Frame, FrameKind};
use std::sync::OnceLock;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static WALKER: CardDef = CardDef {
    name: "Loyalty twice probe",
    types: TypeSet::of(&[CardType::Planeswalker]),
    abilities: &[ability(loyalty(1), nothing, "+1: Nothing.")],
    ..CardDef::BLANK
};

/// A permanent with a loyalty ability that is no planeswalker (Kaito, Bane of Nightmares on his controller's turn).
static NO_WALKER: CardDef = CardDef { name: "Loyalty twice creature", types: TypeSet::of(&[CardType::Creature]), toughness: Some(4), ..WALKER };

/// "You may activate loyalty abilities of this permanent twice this turn rather than only once" (Kaito, Dancing Shadow).
static OF_ITSELF: CardDef = CardDef {
    name: "Loyalty twice of itself",
    lasting_rules: &[LastingRule {
        text: "You may activate loyalty abilities of this permanent twice this turn rather than only once.",
        rule: LastingRuleKind::LoyaltyAbilitiesTwice,
        applies: |_, _, about, id| about == Target::Object(id),
    }],
    ..WALKER
};

fn board() -> RulesGame {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let cards = TABLE.get_or_init(|| CardTable::new([&WALKER, &NO_WALKER, &OF_ITSELF]));
    let mut g = RulesGame::new(cards, &crate::Setup { decks: vec![vec![cards.id_of(&WALKER); 20]; 2], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.frame_push(Frame::new(FrameKind::Priority));
    your_turn(&mut g, 1);
    g
}

fn your_turn(g: &mut RulesGame, number: u32) {
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.number = number;
        t.set_step(Step::PostcombatMain);
    });
    g.state.update_player(YOU, |p| p.turn_began = number);
}

fn walker(g: &mut RulesGame) -> ObjectId {
    permanent(g, &WALKER)
}

fn permanent(g: &mut RulesGame, card: &'static CardDef) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(card), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    crate::counters::put(&mut cx(g), id, CounterKind::Loyalty, 3, YOU, crate::counters::How::Effect);
    id
}

fn cx(g: &mut RulesGame) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn grant(g: &mut RulesGame, player: PlayerId, source: ObjectId) {
    cantrip_api::Game::add_player_effect(&mut cx(g), player, source, EffectKind::LoyaltyTwice, Duration::EndOfTurn);
}

/// How many times in a row the walker's ability is offered and activated, each activation leaving the stack at once.
fn activations(g: &mut RulesGame, walker: ObjectId) -> usize {
    (0..5)
        .take_while(|_| {
            if !priority_options(&mut cx(g), YOU).into_iter().any(|o| o.source == Some(walker) && o.index == 0) {
                return false;
            }
            let ability = g.chars(walker).abilities().next().expect("the ability");
            activate(&mut cx(g), YOU, walker, ability, 0, &[], None, None, None).expect("an offered ability is activated");
            while g.state.stack_pop().is_some() {}
            true
        })
        .count()
}

#[test]
fn a_permanent_that_is_no_planeswalker_is_still_activated_once() {
    let mut g = board();
    let (planeswalker, creature) = (walker(&mut g), permanent(&mut g, &NO_WALKER));
    grant(&mut g, YOU, planeswalker);
    assert_eq!(activations(&mut g, creature), 1);
    assert_eq!(activations(&mut g, planeswalker), 2);
}

#[test]
fn once_without_the_effect_and_twice_with_it() {
    let mut g = board();
    let (first, second) = (walker(&mut g), walker(&mut g));
    assert_eq!(activations(&mut g, first), 1);
    grant(&mut g, YOU, first);
    assert_eq!(activations(&mut g, first), 1, "one was used before the effect began");
    assert_eq!(activations(&mut g, second), 2, "each planeswalker has two of its own");
}

#[test]
fn two_such_effects_still_allow_only_two() {
    let mut g = board();
    let id = walker(&mut g);
    grant(&mut g, YOU, id);
    grant(&mut g, YOU, id);
    assert_eq!(activations(&mut g, id), 2);
}

#[test]
fn a_planeswalker_that_arrives_after_the_effect_began_has_two() {
    let mut g = board();
    let source = walker(&mut g);
    grant(&mut g, YOU, source);
    cx(&mut g).st().zone_remove(Zone::BATTLEFIELD, source);
    let later = walker(&mut g);
    assert_eq!(activations(&mut g, later), 2);
}

#[test]
fn an_opponents_effect_allows_you_nothing() {
    let mut g = board();
    let id = walker(&mut g);
    grant(&mut g, THEM, id);
    assert_eq!(activations(&mut g, id), 1);
}

#[test]
fn additional_activations_are_counted_on_top_of_the_two() {
    let mut g = board();
    let id = walker(&mut g);
    grant(&mut g, YOU, id);
    cantrip_api::Game::allow_extra_loyalty_activations(&mut cx(&mut g), id, 2);
    assert_eq!(activations(&mut g, id), 4);
}

fn grant_one_more(g: &mut RulesGame, player: PlayerId, source: ObjectId) {
    cantrip_api::Game::add_player_effect(&mut cx(g), player, source, EffectKind::ExtraLoyaltyActivation, Duration::EndOfTurn);
}

/// `EffectKind::ExtraLoyaltyActivation` (The Chain Veil's rulings): each adds one activation of each planeswalker its controller has,
/// those activated before it and those that arrive later alike, and of no other permanent and no other player's.
#[test]
fn each_additional_activation_adds_up_for_every_planeswalker_of_its_controller() {
    let mut g = board();
    let (first, creature) = (walker(&mut g), permanent(&mut g, &NO_WALKER));
    assert_eq!(activations(&mut g, first), 1);
    grant_one_more(&mut g, YOU, first);
    assert_eq!(activations(&mut g, first), 1, "one more than the one used before");
    grant_one_more(&mut g, YOU, first);
    assert_eq!(activations(&mut g, first), 1, "and one more");
    let later = walker(&mut g);
    assert_eq!(activations(&mut g, later), 3);
    assert_eq!(activations(&mut g, creature), 1, "no planeswalker");
    let mut g = board();
    let id = walker(&mut g);
    grant_one_more(&mut g, THEM, id);
    assert_eq!(activations(&mut g, id), 1, "an opponent's");
}

/// On top of "twice rather than only once" and of what one permanent is allowed.
#[test]
fn additional_activations_of_every_planeswalker_are_on_top_of_the_others() {
    let mut g = board();
    let id = walker(&mut g);
    grant(&mut g, YOU, id);
    grant_one_more(&mut g, YOU, id);
    cantrip_api::Game::allow_extra_loyalty_activations(&mut cx(&mut g), id, 1);
    assert_eq!(activations(&mut g, id), 4);
}

/// The timing of loyalty abilities still holds (The Chain Veil's ruling, CR 606.3).
#[test]
fn an_additional_activation_keeps_to_sorcery_timing() {
    let mut g = board();
    let id = walker(&mut g);
    grant_one_more(&mut g, YOU, id);
    g.state.update_turn(|t| t.set_step(Step::End));
    assert_eq!(activations(&mut g, id), 0);
}

/// `LastingRuleKind::LoyaltyAbilitiesTwice`: of the one permanent it names, for the player whose effect it is, and twice at most
/// beside `EffectKind::LoyaltyTwice`.
#[test]
fn a_rule_about_one_permanent_allows_two_of_it_alone() {
    let mut g = board();
    let (named, other) = (permanent(&mut g, &OF_ITSELF), permanent(&mut g, &OF_ITSELF));
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&OF_ITSELF), index: 0, about: Target::Object(named), value: 0 };
    cantrip_api::Game::add_player_effect(&mut cx(&mut g), YOU, named, kind, Duration::EndOfTurn);
    assert_eq!(activations(&mut g, other), 1);
    assert_eq!(activations(&mut g, named), 2);
    let mut g = board();
    let named = permanent(&mut g, &OF_ITSELF);
    cantrip_api::Game::add_player_effect(&mut cx(&mut g), YOU, named, kind, Duration::EndOfTurn);
    grant(&mut g, YOU, named);
    assert_eq!(activations(&mut g, named), 2, "twice, not four times");
    let mut g = board();
    let named = permanent(&mut g, &OF_ITSELF);
    cantrip_api::Game::add_player_effect(&mut cx(&mut g), THEM, named, kind, Duration::EndOfTurn);
    assert_eq!(activations(&mut g, named), 1, "an opponent's");
}
