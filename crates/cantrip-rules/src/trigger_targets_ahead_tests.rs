//! The targets of a triggered ability of several slots, where a later slot reads an earlier choice (CR 601.2c, 603.3d): a first target
//! that would leave a later slot without a legal one is not offered, and with no way to choose them all the ability is removed
//! from the stack before anything is asked. Over test cards played through the game's own priority.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};

const P0: PlayerId = PlayerId(0);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}
/// "Target permanent that player controls", "that player" being the first target.
fn permanent_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!((t, q.chosen_targets().first()), (Target::Object(id), Some(&Target::Player(p))) if q.is_on_battlefield(id) && q.controller(id) == p)
}
/// "Target creature that player controls": there is none in these games.
fn creature_that_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    permanent_that_player_controls(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Creature))
}

static PERMANENT: CardDef = CardDef {
    name: "Targets Ahead Test Permanent",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(triggers::THIS_ENTERS, nothing, "When this artifact enters, choose target player and target permanent that player controls.")
        .targets(&[targets::PLAYER, target(permanent_that_player_controls)])],
    ..CardDef::BLANK
};
static CREATURE: CardDef = CardDef {
    name: "Targets Ahead Test Creature",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(triggers::THIS_ENTERS, nothing, "When this artifact enters, choose target player and target creature that player controls.")
        .targets(&[targets::PLAYER, target(creature_that_player_controls)])],
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Targets Ahead Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// Every list of targets P0 is offered as `def` enters under their control, the first of each chosen, until the turn is over.
fn offered(def: &'static CardDef) -> Vec<Vec<Target>> {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PERMANENT, &CREATURE, &FILLER])));
    let deck = |first: &'static CardDef| {
        let mut d = vec![table.id_of(first)];
        d.extend(std::iter::repeat_n(table.id_of(&FILLER), 30));
        d
    };
    let mut g = Game::new(table, &Setup { decks: vec![deck(def), deck(&FILLER)], ..Default::default() });
    g.verify = true;
    let (mut lists, mut cast) = (Vec::new(), false);
    for _ in 0..100 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        if g.state.turn.step() == Step::End {
            assert!(cast, "the artifact was never cast");
            return lists;
        }
        let answer = match &request.kind {
            RequestKind::Priority { options } => {
                let option = options.iter().find(|o| request.player == P0 && o.kind == ActionKind::CastSpell);
                cast |= option.is_some();
                option.map_or(Answer::Pass, |o| Answer::Act(Action::of(o)))
            }
            RequestKind::ChooseTarget { candidates, .. } => {
                lists.push(candidates.clone());
                Answer::Targets(vec![candidates[0]])
            }
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    panic!("the turn never ended");
}

/// P1 controls no permanent, so only P0 can be the first target; the second is then the artifact itself.
#[test]
fn a_first_target_that_leaves_no_second_is_not_offered() {
    let lists = offered(&PERMANENT);
    assert_eq!(lists.len(), 2);
    assert_eq!(lists[0], [Target::Player(P0)]);
    assert_eq!(lists[1].len(), 1);
}

/// Neither player controls a creature: nothing is asked.
#[test]
fn with_no_second_target_for_any_first_nothing_is_asked() {
    assert!(offered(&CREATURE).is_empty());
}
