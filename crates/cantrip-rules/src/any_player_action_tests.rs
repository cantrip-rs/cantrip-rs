//! An action a permanent lets any player take any time they have priority (CR 116.2d; `CardDef::any_player_actions`: Leonin
//! Arbiter's "any player may pay {2} ..."), over a test card: offered to each player it says, whoever controls the permanent;
//! paid for by the one who takes it, and done at once with no stack (CR 116.1, 116.3), that player keeping priority.

use crate::{Game, Setup, describe};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const OPPONENT: PlayerId = PlayerId(1);
const TEXT: &str = "Any player may pay {1}: that player gains 1 life. Each player does this only once each turn.";

fn gain_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    g.note_done(item);
    Ok(())
}
fn once_each_turn(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    let action = asker.instance().map(|rule| AbilityInstance::new(AbilityRef::delayed(rule.ability.card, 0), Acquired::OWN));
    action.is_some_and(|action| !q.history().done(asker.source, action, player))
}
static OFFERER: CardDef = CardDef {
    name: "Any Player Test Offerer",
    types: TypeSet::of(&[CardType::Artifact]),
    any_player_actions: &[AnyPlayerAction { ability: 0, offered: once_each_turn }],
    delayed: &[ability(cost("{1}"), gain_one, TEXT).special_action()],
    ..CardDef::BLANK
};
/// "All permanents lose all abilities."
static STRIPPER: CardDef = CardDef {
    name: "Any Player Test Stripper",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[loses_all_abilities(|_, _, _, chars| chars.is(CardType::Artifact), "Artifacts lose all abilities.")],
    ..CardDef::BLANK
};
static LAND: CardDef = CardDef { name: "Any Player Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// The first turn, before anything is asked, with `permanents` of yours on the battlefield.
fn game(permanents: &[&'static CardDef]) -> (Game, Vec<ObjectId>) {
    let table = Box::leak(Box::new(CardTable::new([&OFFERER, &STRIPPER, &LAND])));
    let filler = table.id_of(&LAND);
    let mut g = Game::new(table, &Setup { decks: vec![vec![filler; 30], vec![filler; 30]], ..Default::default() });
    let ids = permanents
        .iter()
        .map(|def| {
            let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::BATTLEFIELD));
            g.state.zone_push(Zone::BATTLEFIELD, id);
            id
        })
        .collect();
    g.state.see_statics();
    (g, ids)
}

/// Passes until `player` has priority in the first precombat main phase, with one {C} more in their pool.
fn priority_of(g: &mut Game, player: PlayerId) -> Vec<ActionOption> {
    for _ in 0..50 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let RequestKind::Priority { options } = r.kind else { panic!("unexpected {:?}", r.kind) };
        if r.player == player && g.state.turn.step() == Step::PrecombatMain {
            return options;
        }
        g.answer(r.id, r.player, Answer::Pass).unwrap();
    }
    panic!("priority never came");
}

fn offers(options: &[ActionOption], source: ObjectId) -> Vec<ActionOption> {
    options.iter().filter(|o| o.source == Some(source)).cloned().collect()
}

/// Each player is offered it, named by its text, pays for it from their own pool and has its effect; it uses no stack, that
/// player still has priority, and it is offered no more to them alone.
#[test]
fn each_player_takes_it_for_themself_with_no_stack() {
    let (mut g, ids) = game(&[&OFFERER]);
    for player in [YOU, OPPONENT] {
        // The mana is there before the priority it is spent in is asked for.
        g.state.add_mana(player, Mana::C, 1, ObjectId::NONE, None, ManaLasts::Turn, false);
    }
    for player in [YOU, OPPONENT] {
        let option = offers(&priority_of(&mut g, player), ids[0]).pop().expect("it is offered");
        assert!(describe(g.cards, &g.state, &g.log, &option).contains(TEXT), "{}", describe(g.cards, &g.state, &g.log, &option));
        let before = g.state.player(player).life;
        let r = g.pending().cloned().unwrap();
        g.answer(r.id, player, Answer::Act(Action::of(&option))).unwrap();
        while let Some(RequestKind::PayCosts { options, .. }) = { g.run(); g.pending().map(|r| r.kind.clone()) } {
            let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("the pool pays").clone();
            let r = g.pending().cloned().unwrap();
            g.answer(r.id, player, Answer::Act(Action::of(&pay))).unwrap();
        }
        assert!(g.state.stack.is_empty());
        assert_eq!(g.state.player(player).life, before + 1);
        assert_eq!(g.pending().map(|r| r.player), Some(player), "they keep priority");
        assert!(offers(&priority_of(&mut g, player), ids[0]).is_empty(), "once each");
    }
}

/// One that has lost its abilities offers it to nobody (CR 613.1f); each of two offers its own.
#[test]
fn each_permanent_with_its_abilities_offers_its_own() {
    let (mut g, ids) = game(&[&OFFERER, &OFFERER]);
    let options = crate::special::own_special_actions(&g, g.cards, OPPONENT);
    assert_eq!(options.iter().map(|a| a.source).collect::<Vec<_>>(), ids);
    let stripper = g.state.push_obj(Obj::new(g.cards.id_of(&STRIPPER), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, stripper);
    g.state.see_statics();
    assert!(crate::special::own_special_actions(&g, g.cards, OPPONENT).is_empty());
}
