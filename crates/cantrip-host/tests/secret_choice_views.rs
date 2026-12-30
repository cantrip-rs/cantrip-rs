//! A creature type or a player chosen in secret as each player is shown it (CR 607.2d): to the player who chose it, and to no one else, until
//! it is revealed as a cost is paid, and then to everyone, as the type or player of the ability on the stack.

use std::collections::HashSet;

use cantrip_engine::*;
use cantrip_host::handles::HandleSpace;
use cantrip_host::protocol::*;
use cantrip_host::view::player_view;
use cantrip_mechanics::{choose, players};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Secret View Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

const AMONG: [Subtype; 3] = [Subtype::Human, Subtype::Merfolk, Subtype::Goblin];

/// "{0}: Secretly choose Human, Merfolk, or Goblin."
fn choose_in_secret(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let ask = RequestKind::ChooseSubtype { source: item.object, choices: AMONG.to_vec(), purpose: WordUse::Chosen };
    let Answer::Subtype(chosen) = g.ask(item.controller, ask)? else { unreachable!("a subtype") };
    let by = g.linked(item);
    g.remember_secret_subtype(by, chosen, AMONG, item.controller);
    Ok(())
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static ENCHANTMENT: CardDef = CardDef {
    name: "Secret View Enchantment",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[
        ability(Cost::NONE, choose_in_secret, "{0}: Secretly choose Human, Merfolk, or Goblin."),
        ability(SACRIFICE_THIS.and(REVEAL_SECRET_TYPE), nothing, "Sacrifice this enchantment, Reveal the creature type you chose: Nothing."),
    ],
    ..CardDef::BLANK
};

static WATCHER: CardDef = CardDef {
    name: "Secret View Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[ability(SACRIFICE_THIS.and(REVEAL_SECRET_PLAYER), nothing, "Sacrifice this enchantment, Reveal the player you chose: Nothing.")],
    ..CardDef::BLANK
};

/// "{0}: Each player secretly chooses a number 0 or greater, then all players reveal those numbers."
fn choose_numbers(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.choosing_in_turn(ChoicesTold::Together, &mut |g| {
        for player in g.state().apnap().collect::<Vec<_>>() {
            g.ask(player, RequestKind::ChooseNumber { source: item.object, least: 0, most: u32::MAX, heading: "Secretly choose a number" })?;
        }
        Ok(())
    })
}

static NUMBERS: CardDef = CardDef {
    name: "Secret View Numbers",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[ability(Cost::NONE, choose_numbers, "{0}: Each player secretly chooses a number 0 or greater, then all players reveal those numbers.")],
    ..CardDef::BLANK
};

/// "{0}: Secretly choose an opponent." - as Stalking Leonin chooses, as an ability resolves.
fn choose_an_opponent(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).collect();
    let chosen = players::unannounced(g, |g| choose::player(g, item.controller, item.object, opponents, "is the chosen player", 0))?;
    let by = g.linked(item);
    g.remember_secret_player(by, chosen.expect("an opponent"), item.controller);
    Ok(())
}

static STALKER: CardDef = CardDef {
    name: "Secret View Stalker",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[ability(Cost::NONE, choose_an_opponent, "{0}: Secretly choose an opponent.")],
    ..CardDef::BLANK
};

fn game() -> (Game, ObjectId) {
    game_of(2)
}

fn game_of(players: usize) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &ENCHANTMENT, &WATCHER, &NUMBERS, &STALKER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: (0..players).map(|_| deck()).collect(), ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_player(YOU, |p| p.turn_began = 1);
    let id = g.state.push_obj(Obj::new(table.id_of(&ENCHANTMENT), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    (g, id)
}

/// What `viewer` is shown of `object`'s choices, as (key, value).
fn choices_seen(g: &Game, viewer: PlayerId, object: &str) -> Vec<(String, String)> {
    let names = vec!["You".to_string(), "Them".to_string()];
    let view = player_view(g, viewer, &mut HandleSpace::new(), &names, &[false, false], &HashSet::new(), &HashSet::new(), &HashSet::new());
    let shown = view.objects.iter().find(|o| o.name == object && o.zone == Some(ZoneKindView::Battlefield)).expect("it is on the battlefield");
    shown.choices.iter().map(|c| (c.key.clone(), c.value.clone())).collect()
}

fn choose(g: &mut Game, source: ObjectId, subtype: Subtype) {
    activate(g, source, 0, subtype, true);
}

/// Activates ability `index` of `source` and answers what it asks, to the end of the stack if `resolving`.
fn activate(g: &mut Game, source: ObjectId, index: u8, subtype: Subtype, resolving: bool) {
    g.run();
    let r = g.pending().cloned().expect("priority");
    let RequestKind::Priority { options } = &r.kind else { panic!("priority") };
    let option = options.iter().find(|o| o.source == Some(source) && o.kind == ActionKind::ActivateAbility && o.index == index).expect("the ability is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).expect("a legal answer");
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        match &r.kind {
            RequestKind::Priority { .. } if g.state.stack.is_empty() || !resolving => break,
            RequestKind::Priority { .. } => g.answer(r.id, r.player, Answer::Pass).expect("a legal answer"),
            RequestKind::ChooseSubtype { .. } => g.answer(r.id, r.player, Answer::Subtype(subtype)).expect("a legal answer"),
            RequestKind::ChooseNumber { .. } | RequestKind::ChoosePlayer { .. } => break,
            RequestKind::PayCosts { options, .. } => {
                let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("it costs nothing").clone();
                g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}

/// While another player has yet to choose, a number chosen in secret changes nothing any seat is shown, whatever it is, nor the
/// question the next player is asked.
#[test]
fn a_number_chosen_in_secret_shows_nowhere_before_the_reveal() {
    let shown = |number: u32| {
        let (mut g, id) = game();
        let card = g.cards.id_of(&NUMBERS);
        g.state.update_obj(id, |o| o.card = card);
        activate(&mut g, id, 0, Subtype::Goblin, true);
        let r = g.pending().cloned().expect("your number");
        assert_eq!(r.player, YOU);
        g.answer(r.id, YOU, Answer::Announce(number)).expect("any number");
        g.run();
        let asked = g.pending().cloned().expect("their number");
        assert_eq!(asked.player, THEM);
        let names = vec!["You".to_string(), "Them".to_string()];
        let views = [YOU, THEM].map(|viewer| {
            let view = player_view(&g, viewer, &mut HandleSpace::new(), &names, &[false, false], &HashSet::new(), &HashSet::new(), &HashSet::new());
            serde_json::to_string(&view).expect("a view is JSON")
        });
        (views, format!("{asked:?}"), g.log.len())
    };
    let zero = shown(0);
    assert_eq!(zero, shown(6));
    assert_eq!(zero, shown(u32::MAX));
}

/// Whichever opponent is chosen in secret as an ability resolves, the others are shown the same - the whole view, and the same records
/// in the log - and the player who chose is shown whom.
#[test]
fn a_player_chosen_in_secret_as_an_ability_resolves_shows_to_no_other_player() {
    let shown = |chosen: PlayerId| {
        let (mut g, id) = game_of(3);
        let card = g.cards.id_of(&STALKER);
        g.state.update_obj(id, |o| o.card = card);
        activate(&mut g, id, 0, Subtype::Goblin, true);
        let r = g.pending().cloned().expect("your choice");
        g.answer(r.id, YOU, Answer::Player(chosen)).expect("an opponent");
        g.run();
        let names = vec!["You".to_string(), "Them".to_string(), "Third".to_string()];
        let views = [PlayerId(0), PlayerId(1), PlayerId(2)].map(|viewer| {
            let view = player_view(&g, viewer, &mut HandleSpace::new(), &names, &[false; 3], &HashSet::new(), &HashSet::new(), &HashSet::new());
            serde_json::to_string(&view).expect("a view is JSON")
        });
        (views, format!("{:?}", g.log))
    };
    let (them, log) = shown(PlayerId(1));
    let (third, other_log) = shown(PlayerId(2));
    assert_eq!(them[1..], third[1..]);
    assert_eq!(log, other_log);
    assert!(them[0].contains("secret player") && them[0] != third[0], "the chooser sees whom they chose");
    assert!(!them[1].contains("secret player"));
}

/// The player who chose is shown the type; the other player is shown nothing of it - in no key, no value.
#[test]
fn only_the_player_who_chose_is_shown_the_type() {
    let (mut g, enchantment) = game();
    choose(&mut g, enchantment, Subtype::Goblin);
    assert_eq!(choices_seen(&g, YOU, "Secret View Enchantment"), [("secret creature type".to_string(), "Goblin".to_string())]);
    assert_eq!(choices_seen(&g, THEM, "Secret View Enchantment"), []);
}

/// Paying the cost tells everyone: the ability on the stack shows the type to both players, as a type chosen as a cost is shown
/// (CR 601.2h), and the permanent that chose it is gone.
#[test]
fn a_revealed_type_is_shown_to_all_on_the_ability() {
    let (mut g, enchantment) = game();
    choose(&mut g, enchantment, Subtype::Goblin);
    activate(&mut g, enchantment, 1, Subtype::Goblin, false);
    assert_eq!(g.state.stack.len(), 1, "the ability is on the stack");
    for viewer in [YOU, THEM] {
        let names = vec!["You".to_string(), "Them".to_string()];
        let view = player_view(&g, viewer, &mut HandleSpace::new(), &names, &[false, false], &HashSet::new(), &HashSet::new(), &HashSet::new());
        let ability = view.objects.iter().find(|o| o.kind == ObjectKindView::AbilityOnStack).expect("the ability is in the view");
        let seen: Vec<_> = ability.choices.iter().map(|c| (c.key.as_str(), c.value.as_str())).collect();
        assert_eq!(seen, [("creature type", "Goblin")], "shown to {viewer:?}");
    }
    // The permanent that chose it has gone to the graveyard, so no battlefield object of it remains for either to read it from.
    assert!(g.state.battlefield().iter().all(|&id| g.state.obj(id).card != g.cards.id_of(&ENCHANTMENT)));
}

/// A player chosen in secret is shown to who chose them alone, and to all once a cost reveals them. The protection from them that
/// a player then has is shown as theirs.
#[test]
fn a_player_chosen_in_secret_is_shown_to_all_only_once_revealed() {
    let (mut g, watcher) = game();
    let card = g.cards.id_of(&WATCHER);
    let made = cantrip_state::Entered { secret_player: Some((THEM, YOU)), ..Default::default() };
    let choices = <cantrip_state::Choices as cantrip_state::ChoiceRecord>::entered(g.cards.linked_card(card), made);
    g.state.update_obj(watcher, |o| {
        o.card = card;
        o.marks.choices = choices;
    });
    assert_eq!(choices_seen(&g, YOU, "Secret View Watcher"), [("secret player".to_string(), "2".to_string())]);
    assert_eq!(choices_seen(&g, THEM, "Secret View Watcher"), []);
    activate(&mut g, watcher, 0, Subtype::Goblin, false);
    g.state.effect_push(ContinuousEffect {
        source: watcher,
        controller: YOU,
        timestamp: 1,
        affected: watcher,
        kind: EffectKind::PlayerProtectionFromPlayer(THEM),
        duration: Duration::EndOfTurn,
        words: Words::NONE,
    });
    for viewer in [YOU, THEM] {
        let names = vec!["You".to_string(), "Them".to_string()];
        let view = player_view(&g, viewer, &mut HandleSpace::new(), &names, &[false, false], &HashSet::new(), &HashSet::new(), &HashSet::new());
        let ability = view.objects.iter().find(|o| o.kind == ObjectKindView::AbilityOnStack).expect("the ability is in the view");
        let seen: Vec<_> = ability.choices.iter().map(|c| (c.key.as_str(), c.value.as_str())).collect();
        assert_eq!(seen, [("player", "2")], "shown to {viewer:?}");
        let expected = if viewer == YOU { "You have protection from Them" } else { "They have protection from You" };
        assert!(view.players[0].pending_effects.iter().any(|e| e.starts_with(expected)), "{:?}", view.players[0].pending_effects);
    }
}
