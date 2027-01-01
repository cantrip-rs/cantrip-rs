//! The creatures that could attack, as the history keeps them (`Event::CouldAttack`, `History::could_attack_this_turn`):
//! Season of the Witch's "except for creatures that couldn't attack", by the owner's ruling of 2026-11-29. A creature
//! could attack if, as the game was when attackers were declared (CR 508.1), it could have been declared as an attacker of
//! some player, planeswalker or battle with no cost and no unmet condition: an attack that costs something counts for
//! nothing (Propaganda, Ghostly Prison), whether or not it could have been paid; it is per defender, so in a multiplayer
//! game a creature free to attack another player could attack; a restriction in force then (Moat, summoning sickness,
//! defender, tapped) makes one that couldn't, whatever happens to it later; any combat of the turn counts.
//! And the attackers that had to attack (`Event::Attacks::required`): those a requirement applied to as they were declared
//! (CR 506.7, 508.1d), by the 2022-06-10 ruling on Firkraag, Cunning Instigator.

use std::sync::OnceLock;

use cantrip_api::history::History;
use cantrip_engine::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new(cantrip_cards::all()))
}

fn card(name: &str) -> CardId {
    table().find(name).unwrap_or_else(|| panic!("no card {name}"))
}

/// A game of `players`, each with a library of Plains, before its first turn: P0's.
fn game(players: usize) -> Game {
    let deck = || vec![card("Plains"); 30];
    Game::new(table(), &Setup { decks: (0..players).map(|_| deck()).collect(), seed: 1, shuffle: false, opening_chooser: None, ..Default::default() })
}

/// `name` put onto the battlefield under `owner`'s control, there since before the game began.
fn put(game: &mut Game, name: &str, owner: PlayerId) -> ObjectId {
    let id = game.state.push_obj(Obj::new(card(name), owner, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, id);
    game.state.see_statics();
    id
}

/// `name` on the battlefield under `owner`'s control since this turn: summoning sick (CR 302.6).
fn put_sick(game: &mut Game, name: &str, owner: PlayerId) -> ObjectId {
    let id = put(game, name, owner);
    game.state.update_obj(id, |o| o.controlled_since = u32::MAX);
    id
}

/// Plays the game to the end step of its first turn, P0's: every declaration of attackers `declare`'s answer to the
/// creatures eligible for it; every other question `act`'s answer where it has one (an action of P0's at priority), else
/// a cost paid as it can be, no block, and a pass.
fn to_end_step(
    game: &mut Game,
    mut declare: impl FnMut(&[ObjectId]) -> Vec<(ObjectId, Target)>,
    mut act: impl FnMut(&Game, &Request) -> Option<Answer>,
) {
    for _ in 0..5000 {
        game.run();
        if game.state.turn.number > 1 || game.state.turn.step() == Step::End {
            return;
        }
        let Some(request) = game.pending().cloned() else { panic!("the game ended") };
        let acted = if matches!(request.kind, RequestKind::DeclareAttackers { .. }) { None } else { act(game, &request) };
        let answer = match &request.kind {
            RequestKind::DeclareAttackers { eligible, .. } => Answer::Attack(declare(eligible)),
            _ if acted.is_some() => acted.expect("an answer"),
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::PayCosts { options, remaining, .. } => {
                let pay = |kind| options.iter().find(|o| o.kind == kind);
                let pay = if remaining.is_zero() { pay(ActionKind::ConfirmCasting) } else { pay(ActionKind::AssignMana).or_else(|| pay(ActionKind::ActivateAbility)) }
                    .expect("the cost can be paid");
                Answer::Act(Action::of(pay))
            }
            _ => Answer::Pass,
        };
        game.answer(request.id, request.player, answer).unwrap_or_else(|e| panic!("{:?} refused: {e:?}", request.kind));
    }
    panic!("the turn never ended");
}

fn none(_: &[ObjectId]) -> Vec<(ObjectId, Target)> {
    Vec::new()
}

fn nothing(_: &Game, _: &Request) -> Option<Answer> {
    None
}

/// P0's action at priority in `step` on `source`, of `kind`, where it is offered.
fn act_on(game: &Game, request: &Request, step: Step, source: ObjectId, kind: ActionKind) -> Option<Answer> {
    let RequestKind::Priority { options } = &request.kind else { return None };
    if request.player != P0 || game.state.turn.step() != step {
        return None;
    }
    options.iter().find(|o| o.source == Some(source) && o.kind == kind).map(|o| Answer::Act(Action::of(o)))
}

/// `name` in P0's hand.
fn in_hand(game: &mut Game, name: &str) -> ObjectId {
    let id = game.state.push_obj(Obj::new(card(name), P0, Zone::hand(P0)));
    game.state.zone_push(Zone::hand(P0), id);
    id
}

fn could(game: &Game, creature: ObjectId) -> bool {
    History::new(&game.log, game.state.turn.number).could_attack_this_turn(creature)
}

fn records(game: &Game) -> Vec<ObjectId> {
    game.log.iter().filter_map(|r| match r.event { Event::CouldAttack { creature } => Some(creature), _ => None }).collect()
}

/// With nothing restricting attacks, a creature that could attack is recorded whether or not it attacks, and the player
/// declaring none; one tapped, summoning sick or with defender is not (CR 302.6, 508.1a, 702.3b), and haste lets a creature
/// that came under its controller's control this turn attack (CR 702.10b).
#[test]
fn creatures_free_to_attack_are_recorded_whatever_is_declared() {
    let mut g = game(2);
    let bears = put(&mut g, "Grizzly Bears", P0);
    let tapped = put(&mut g, "Llanowar Elves", P0);
    let sick = put_sick(&mut g, "Grizzly Bears", P0);
    let hasty = put_sick(&mut g, "Raging Goblin", P0);
    let wall = put(&mut g, "Wall of Stone", P0);
    let angel = put(&mut g, "Serra Angel", P0);
    let theirs = put(&mut g, "Grizzly Bears", P1);
    // The Elves tapped for mana before combat.
    to_end_step(&mut g, none, |g, r| act_on(g, r, Step::PrecombatMain, tapped, ActionKind::ActivateAbility));
    assert!(g.state.obj(tapped).tapped);
    assert_eq!(records(&g), vec![bears, hasty, angel], "recorded once each, with no attacker declared");
    assert!(could(&g, bears) && could(&g, hasty) && could(&g, angel));
    assert!(!could(&g, tapped) && !could(&g, sick) && !could(&g, wall), "tapped, summoning sick, defender");
    assert!(!could(&g, theirs), "only the active player's creatures attack");
    assert!(!g.log.iter().any(|r| matches!(r.event, Event::Attacks { .. })));
}

/// The record is of this turn only: a creature that could attack last turn but whose controller has had no declaration of
/// attackers since couldn't attack this turn.
#[test]
fn the_record_is_of_this_turn() {
    let mut g = game(2);
    let bears = put(&mut g, "Grizzly Bears", P0);
    to_end_step(&mut g, none, nothing);
    assert!(could(&g, bears));
    assert!(!History::new(&g.log, g.state.turn.number + 1).could_attack_this_turn(bears), "not of the next turn");
}

/// Moat (CR 508.1c): creatures without flying can't attack, so only the Angel could; its being destroyed after combat
/// makes nothing of the Bears' that couldn't attack (only the state at the declaration counts).
#[test]
fn moat_spares_the_ground_and_its_leaving_later_changes_nothing() {
    let mut g = game(2);
    let bears = put(&mut g, "Grizzly Bears", P0);
    let angel = put(&mut g, "Serra Angel", P0);
    let moat = put(&mut g, "Moat", P1);
    put(&mut g, "Plains", P0);
    put(&mut g, "Plains", P0);
    let disenchant = in_hand(&mut g, "Disenchant");
    // Disenchant on Moat after combat.
    to_end_step(&mut g, none, |g, r| match act_on(g, r, Step::PostcombatMain, disenchant, ActionKind::CastSpell) {
        Some(Answer::Act(mut action)) => {
            action.targets = vec![Target::Object(moat)];
            Some(Answer::Act(action))
        }
        other => other,
    });
    assert!(!g.state.battlefield().contains(&moat), "Moat is gone by the end step");
    assert_eq!(records(&g), vec![angel]);
    assert!(!could(&g, bears));
}

/// Propaganda on the only opponent: every attack costs {2}, so no creature could attack, though each may attack by paying;
/// whether the player could have paid is never asked (they could here, with four Plains, and it changes nothing).
#[test]
fn propaganda_on_the_only_opponent_leaves_no_creature_that_could_attack() {
    let mut g = game(2);
    let bears = put(&mut g, "Grizzly Bears", P0);
    put(&mut g, "Propaganda", P1);
    for _ in 0..4 {
        put(&mut g, "Plains", P0);
    }
    let mut asked = false;
    to_end_step(&mut g, |eligible| {
        asked = true;
        assert_eq!(eligible, &[bears], "it may still attack, paying");
        Vec::new()
    }, nothing);
    assert!(asked);
    assert!(records(&g).is_empty());
    assert!(!could(&g, bears));
}

/// It is per defender (CR 508.1b): with three players, Ghostly Prison taxes attacks on its controller alone, and the Bears
/// could attack the other opponent for free; with Propaganda on that one too, no creature could attack.
#[test]
fn a_creature_free_to_attack_another_opponent_could_attack() {
    let mut g = game(3);
    let bears = put(&mut g, "Grizzly Bears", P0);
    put(&mut g, "Ghostly Prison", P1);
    to_end_step(&mut g, none, nothing);
    assert!(could(&g, bears));

    let mut g = game(3);
    let bears = put(&mut g, "Grizzly Bears", P0);
    put(&mut g, "Ghostly Prison", P1);
    put(&mut g, "Propaganda", P2);
    to_end_step(&mut g, none, nothing);
    assert!(!could(&g, bears));
}

/// A declaration taken back for its cost unpaid (CR 508.1, 508.1h) is asked again, and the creatures that could attack are
/// recorded once: as attackers were first to be declared, never again for the declaration asked anew.
#[test]
fn a_declaration_taken_back_records_the_creatures_that_could_attack_once() {
    let mut g = game(3);
    let bears = put(&mut g, "Grizzly Bears", P0);
    put(&mut g, "Ghostly Prison", P1);
    let mut declarations = 0;
    let mut cancelled = false;
    to_end_step(&mut g, |_| {
        declarations += 1;
        if declarations == 1 { vec![(bears, Target::Player(P1))] } else { Vec::new() }
    }, |_, r| match &r.kind {
        RequestKind::PayCosts { options, .. } if !cancelled => {
            cancelled = true;
            options.iter().find(|o| o.kind == ActionKind::CancelCasting).map(|o| Answer::Act(Action::of(o)))
        }
        _ => None,
    });
    assert!(cancelled && declarations == 2, "the declaration paying for Ghostly Prison was taken back and asked again");
    assert_eq!(records(&g), vec![bears]);
    assert!(could(&g, bears));
}

/// A creature that entered after the declaration (CR 400.7: a new object) couldn't attack, and neither could one that was
/// summoning sick then, however long it has been there by the end step.
#[test]
fn a_creature_that_entered_after_the_declaration_could_not_attack() {
    let mut g = game(2);
    let bears = put(&mut g, "Grizzly Bears", P0);
    put(&mut g, "Forest", P0);
    put(&mut g, "Forest", P0);
    let card = in_hand(&mut g, "Grizzly Bears");
    // Cast after combat.
    to_end_step(&mut g, none, |g, r| act_on(g, r, Step::PostcombatMain, card, ActionKind::CastSpell));
    let late = g.state.battlefield().iter().copied().find(|&id| id != bears && g.state.obj(id).card == g.state.obj(bears).card).expect("cast after combat");
    assert!(could(&g, bears));
    assert!(!could(&g, late));
}

/// Each attacker declared this turn, and whether it had to attack.
fn had_to(game: &Game) -> Vec<(ObjectId, bool)> {
    game.log.iter().filter_map(|r| match r.event { Event::Attacks { attacker, required, .. } => Some((attacker, required)), _ => None }).collect()
}

/// CR 508.1d: a creature an ability of its own (Juggernaut) or an effect (a goad, "attacks that player if able") says attacks had
/// to; one beside it that nothing says so of did not.
#[test]
fn an_attacker_a_requirement_applied_to_as_it_was_declared_had_to_attack() {
    let mut g = game(3);
    let juggernaut = put(&mut g, "Juggernaut", P0);
    let bears = put(&mut g, "Grizzly Bears", P0);
    let goaded = put(&mut g, "Grizzly Bears", P0);
    let aimed = put(&mut g, "Grizzly Bears", P0);
    for (creature, controller, kind) in [(goaded, P1, EffectKind::Goaded), (aimed, P1, EffectKind::MustAttackAt(Target::Player(P2)))] {
        let timestamp = g.state.timestamp();
        g.state.effect_push(ContinuousEffect { source: juggernaut, controller, timestamp, affected: creature, kind, duration: Duration::Indefinite, words: Words::NONE });
    }
    let attacks = [(juggernaut, P1), (bears, P1), (goaded, P2), (aimed, P2)].map(|(id, at)| (id, Target::Player(at)));
    to_end_step(&mut g, |_| attacks.to_vec(), nothing);
    assert_eq!(had_to(&g), vec![(juggernaut, true), (bears, false), (goaded, true), (aimed, true)]);
}

/// CR 506.7: what counts is that a requirement applied to it, not that it was obeyed or that it bound: a creature told to attack a
/// player behind a Ghostly Prison, which nobody need pay for (CR 508.1d), had to attack though it attacks another player.
#[test]
fn a_requirement_left_unobeyed_for_a_cost_still_made_it_have_to_attack() {
    let mut g = game(3);
    let aimed = put(&mut g, "Grizzly Bears", P0);
    let prison = put(&mut g, "Ghostly Prison", P2);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::MustAttackAt(Target::Player(P2));
    g.state.effect_push(ContinuousEffect { source: prison, controller: P2, timestamp, affected: aimed, kind, duration: Duration::Indefinite, words: Words::NONE });
    to_end_step(&mut g, |_| vec![(aimed, Target::Player(P1))], nothing);
    assert_eq!(had_to(&g), vec![(aimed, true)]);
}

/// The ruling: "each opponent must attack ... with at least one creature" (Trove of Temptation) requires a player to attack, and
/// the only creature that could have met it didn't have to. "If a creature an opponent controls attacks, all creatures that
/// opponent controls attack if able" (War's Toll) is about each creature, and applies to any declaration with an attacker.
#[test]
fn a_requirement_on_the_player_is_none_of_the_creatures() {
    for (permanent, required) in [("Trove of Temptation", false), ("War's Toll", true)] {
        let mut g = game(2);
        let bears = put(&mut g, "Grizzly Bears", P0);
        put(&mut g, permanent, P1);
        to_end_step(&mut g, |_| vec![(bears, Target::Player(P1))], nothing);
        assert_eq!(had_to(&g), vec![(bears, required)], "{permanent}");
    }
}

/// Two combats in a turn (Aurelia, the Warleader): each declaration records what could attack then, and a creature that
/// could attack at the first, tapped for mana before the second, could attack.
#[test]
fn a_creature_that_could_attack_in_any_combat_of_the_turn_could_attack() {
    let mut g = game(2);
    let aurelia = put(&mut g, "Aurelia, the Warleader", P0);
    let elves = put(&mut g, "Llanowar Elves", P0);
    let mut declarations = 0;
    to_end_step(&mut g, |eligible| {
        declarations += 1;
        if declarations == 1 {
            vec![(aurelia, Target::Player(P1))]
        } else {
            assert!(!eligible.contains(&elves), "tapped by now");
            Vec::new()
        }
    }, |g, r| act_on(g, r, Step::EndOfCombat, elves, ActionKind::ActivateAbility));
    assert_eq!(declarations, 2, "Aurelia's additional combat");
    assert_eq!(records(&g), vec![aurelia, elves, aurelia], "Aurelia (vigilance) at both, the Elves at the first");
    assert!(could(&g, elves));
}

/// Two players who each have "you choose which creatures attack this turn" (Master Warcraft): the last one counts, and as they leave the
/// game as they are asked, the other chooses (CR 800.4a). Once who attacks is chosen, the active player is asked what each of them
/// attacks, and nothing else of them may be answered; the one who chose leaves at that question, and the whole declaration is the active
/// player's again, without them to attack. The creatures that could attack are recorded once for all of it.
#[test]
fn a_player_choosing_who_attacks_may_leave_as_either_half_of_the_declaration_is_asked() {
    let mut g = game(4);
    let bears = put(&mut g, "Grizzly Bears", P0);
    let giant = put(&mut g, "Hill Giant", P0);
    for controller in [P1, P2] {
        let timestamp = g.state.timestamp();
        g.state.effect_push(ContinuousEffect { source: bears, controller, timestamp, affected: bears, kind: EffectKind::ChoosesAttackers, duration: Duration::EndOfTurn, words: Words::NONE });
    }
    let declaration = |g: &mut Game| {
        for _ in 0..100 {
            g.run();
            let request = g.pending().cloned().expect("a question");
            if let RequestKind::DeclareAttackers { eligible, players, requirements, .. } = &request.kind {
                return (request.clone(), eligible.clone(), players.clone(), requirements.clone());
            }
            g.answer(request.id, request.player, Answer::Pass).expect("a pass");
        }
        panic!("attackers were never asked for");
    };
    let at = Target::Player;
    let p3 = PlayerId(3);
    let (asked, eligible, _, rules) = declaration(&mut g);
    assert_eq!((asked.player, rules.only_who, rules.chosen_by), (P2, true, Some(P2)));
    assert_eq!(eligible, vec![bears, giant]);
    g.concede(P2);

    let (asked, _, players, rules) = declaration(&mut g);
    assert_eq!((asked.player, rules.only_who, rules.chosen_by), (P1, true, Some(P1)));
    assert_eq!(players, vec![P1, p3]);
    g.answer(asked.id, P1, Answer::Attack(vec![(bears, at(P1))])).expect("the Bears attack");

    let (asked, eligible, _, rules) = declaration(&mut g);
    assert_eq!((asked.player, rules.only_who, rules.chosen_by), (P0, false, Some(P1)));
    assert_eq!(eligible, vec![bears]);
    for refused in [vec![], vec![(giant, at(p3))], vec![(bears, at(p3)), (giant, at(p3))]] {
        assert!(g.answer(asked.id, P0, Answer::Attack(refused)).is_err());
    }
    g.concede(P1);

    let (asked, eligible, players, rules) = declaration(&mut g);
    assert_eq!((asked.player, rules.only_who, rules.chosen_by), (P0, false, None));
    assert_eq!((eligible, players), (vec![bears, giant], vec![p3]));
    g.answer(asked.id, P0, Answer::Attack(vec![(giant, at(p3))])).expect("the Giant attacks");
    g.run();
    assert_eq!(g.state.attackers.iter().map(|a| a.id).collect::<Vec<_>>(), vec![giant]);
    assert_eq!(records(&g), vec![bears, giant]);
}
