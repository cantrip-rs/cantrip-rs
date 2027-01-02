//! Dice rolled with one more and the lowest ignored (CR 706.6), over a test card with Wyll, Blade of Frontiers's rule; and results
//! the roller changes by abilities of their permanents (CR 706.2a), over test cards with Night Shift of the Living Dead's and
//! Xenosquirrels's.

use crate::{Cx, Frame, FrameKind, Game, Setup};
use cantrip_api::*;

/// "If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest roll."
fn you_roll(_: &dyn Query, me: &Asker, player: PlayerId) -> bool {
    player == me.controller
}

static DICE: CardDef = CardDef { name: "Dice Test Relic", types: TypeSet::of(&[CardType::Artifact]), dice_rules: &[you_roll], ..CardDef::BLANK };

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// Rolls a six-sided die for `player` with `relics` Relics on `YOU`'s battlefield and the dice forced to show `faces`; the roll,
/// and every die the history has.
fn roll(relics: usize, player: PlayerId, faces: &[u8], modifier: i32) -> (Roll, Vec<Event>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&DICE])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    for _ in 0..relics {
        let id = game.state.push_obj(Obj::new(table.id_of(&DICE), YOU, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
    }
    game.state.see_statics();
    game.state.force_rolls(faces);
    game.state.frame_push(Frame::new(FrameKind::Settle));
    let frame = game.state.agenda.len() - 1;
    let mut cx = Cx { g: &mut game, frame, cursor: 0, mana_source: None, entering: None, damage: None, lineage: Vec::new(), asked_at: None, doer: None, producing: None, reached: None };
    let rolled = cantrip_api::Game::roll_die_modified(&mut cx, player, 6, modifier);
    let dice = cx.g.log.iter().map(|r| r.event).filter(|e| matches!(e, Event::DieRolled { .. })).collect();
    (rolled, dice)
}

/// The lower of the two dice never happened, whichever was rolled first: the history has one die. A modifier is added to the
/// die that counts (CR 706.2).
#[test]
fn the_lowest_of_two_dice_is_ignored_and_not_recorded() {
    for faces in [[2, 5], [5, 2]] {
        let (rolled, dice) = roll(1, YOU, &faces, 3);
        assert_eq!((rolled.natural, rolled.result), (5, 8));
        assert_eq!(dice, vec![Event::DieRolled { player: YOU, sides: 6, natural: 5, result: 8 }]);
    }
}

/// Two such abilities each add a die and each ignore the lowest left.
#[test]
fn two_of_them_roll_three_dice_and_keep_the_highest() {
    let (rolled, dice) = roll(2, YOU, &[2, 6, 4], 0);
    assert_eq!(rolled.natural, 6);
    assert_eq!(dice.len(), 1);
}

/// An opponent's roll, and a roll with none of them on the battlefield, is the one die as it falls.
#[test]
fn another_players_roll_is_one_die() {
    assert_eq!(roll(1, THEM, &[2, 5], 0).0.natural, 2);
    assert_eq!(roll(0, YOU, &[2, 5], 0).0.natural, 2);
}

/// "After you roll a die, you may pay 1 life. If you do, increase or decrease the result by 1. Do this only once each turn."
static SHIFT: CardDef = CardDef {
    name: "Shift Test Relic",
    types: TypeSet::of(&[CardType::Artifact]),
    roll_modifiers: &[RollModifier {
        applies: |g, me, player| player == me.controller && g.payable_resolution_life(player) >= 1,
        pay: |g, me| { g.pay_life(me.controller, 1); Ok(true) },
        cost: "Pay 1 life",
        once_each_turn: true,
    }],
    ..CardDef::BLANK
};

/// "After you roll a die, you may remove a charge counter from this. If you do, increase or decrease the result by 1."
static SQUIRREL: CardDef = CardDef {
    name: "Squirrel Test Relic",
    types: TypeSet::of(&[CardType::Artifact]),
    roll_modifiers: &[RollModifier {
        applies: |g, me, player| player == me.controller && g.obj(me.source).counters(CounterKind::Charge) > 0,
        pay: |g, me| Ok(g.remove_counters(me.source, CounterKind::Charge, 1) == 1),
        cost: "Remove a charge counter",
        once_each_turn: false,
    }],
    ..CardDef::BLANK
};

/// A game with `relics` on `YOU`'s battlefield, two charge counters on each, the dice forced to show `faces`, and a frame to
/// settle in that has `YOU`'s `answers` to its questions.
fn game_with(relics: &[&'static CardDef], faces: &[u8], answers: &[u8]) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&DICE, &SHIFT, &SQUIRREL])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let mut placed = Vec::new();
    for relic in relics {
        let id = game.state.push_obj(Obj::new(table.id_of(relic), YOU, Zone::BATTLEFIELD));
        placed.push(id);
        game.state.zone_push(Zone::BATTLEFIELD, id);
    }
    game.state.see_statics();
    game.state.force_rolls(faces);
    let mut frame = Frame::new(FrameKind::Settle);
    frame.answers = answers.iter().map(|&mode| (Some(YOU), Answer::Modes(vec![mode]))).collect();
    game.state.frame_push(frame);
    for id in placed {
        cantrip_api::Game::add_counters(&mut Cx { doer: Some(YOU), ..cx(&mut game) }, id, CounterKind::Charge, 2);
    }
    game
}

fn cx(game: &mut Game) -> Cx<'_> {
    let frame = game.state.agenda.len() - 1;
    Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, damage: None, lineage: Vec::new(), asked_at: None, doer: None, producing: None, reached: None }
}

/// The modes of the question left unanswered.
fn asked(game: &Game) -> Option<Vec<Label>> {
    match &game.state.agenda.last()?.pending.as_ref()?.kind {
        RequestKind::ChooseModes { modes, .. } => Some(modes.clone()),
        _ => None,
    }
}

fn d6(cx: &mut Cx, player: PlayerId) -> i32 {
    cantrip_api::Game::roll_die(cx, player, 6).result
}

/// The die is seen first: the choice names the result as it is and one more and one less for each ability.
#[test]
fn the_choice_shows_the_result_and_what_each_ability_makes_it() {
    let mut game = game_with(&[&SHIFT, &SQUIRREL], &[4], &[]);
    d6(&mut cx(&mut game), YOU);
    let changed = |result, cost| Label::DieResult { result, cost: Some(cost) };
    let expected = vec![
        Label::DieResult { result: 4, cost: None },
        changed(5, "Pay 1 life"),
        changed(3, "Pay 1 life"),
        changed(5, "Remove a charge counter"),
        changed(3, "Remove a charge counter"),
    ];
    assert_eq!(asked(&game), Some(expected));
}

/// Paid, the result goes up or down by one, past the die's sides either way, and the natural result stays; the roll recorded has
/// the result it has in the end. Kept, nothing is paid.
#[test]
fn a_paid_ability_changes_the_result_alone_and_a_kept_result_costs_nothing() {
    for (face, answer, result, life) in [(6, 1, 7, 19), (1, 2, 0, 19), (3, 0, 3, 20)] {
        let mut game = game_with(&[&SHIFT], &[face], &[answer]);
        let mut cx = cx(&mut game);
        let rolled = cantrip_api::Game::roll_die(&mut cx, YOU, 6);
        assert_eq!((rolled.natural, rolled.result), (u32::from(face), result));
        assert_eq!(cx.state().player(YOU).life, life);
        let dice: Vec<Event> = cx.g.log.iter().map(|r| r.event).filter(|e| matches!(e, Event::DieRolled { .. })).collect();
        assert_eq!(dice, vec![Event::DieRolled { player: YOU, sides: 6, natural: face, result }]);
    }
}

/// "Do this only once each turn" is used up by paying, not by keeping the result.
#[test]
fn once_each_turn_is_used_up_by_paying() {
    let mut game = game_with(&[&SHIFT], &[3, 3, 3], &[0, 1]);
    let mut cx = cx(&mut game);
    assert_eq!([d6(&mut cx, YOU), d6(&mut cx, YOU), d6(&mut cx, YOU)], [3, 4, 3]);
    assert!(asked(&game).is_none());
}

/// Several abilities are applied one at a time (CR 706.2b), each once to a roll: one with a second counter left is not offered
/// again for that roll, and is for the next.
#[test]
fn several_abilities_each_apply_once_to_a_roll() {
    let mut game = game_with(&[&SQUIRREL, &SHIFT], &[3, 3], &[1, 1, 2, 1]);
    let mut cx = cx(&mut game);
    assert_eq!(d6(&mut cx, YOU), 5);
    assert_eq!(d6(&mut cx, YOU), 2);
    // Neither has anything left: no fourth answer is taken.
    assert_eq!(cx.cursor, 3);
}

/// The one who rolled, no one else, changes the result; and the ability needs its cost to be payable.
#[test]
fn an_opponents_roll_is_not_changed() {
    let mut game = game_with(&[&SHIFT, &SQUIRREL], &[3], &[]);
    assert_eq!(d6(&mut cx(&mut game), THEM), 3);
    assert!(asked(&game).is_none());
}

/// "Roll [three dice] and ignore all but the highest": one die was rolled (CR 706.6), its modifier added once; another die an
/// ability adds is one more to choose from.
#[test]
fn all_but_the_highest_of_several_dice_are_ignored() {
    for (relics, faces, natural) in [(&[][..], &[2, 5, 3, 6][..], 5), (&[&DICE], &[2, 5, 3, 6], 6)] {
        let mut game = game_with(relics, faces, &[]);
        let mut cx = cx(&mut game);
        let rolled = cantrip_api::Game::roll_and_keep_highest(&mut cx, YOU, 6, 3, -7);
        assert_eq!((rolled.natural, rolled.result), (natural, natural as i32 - 7));
        assert_eq!(cx.g.log.iter().filter(|r| matches!(r.event, Event::DieRolled { .. })).count(), 1);
    }
}

/// "Roll X six-sided dice" is one roll of X dice (CR 706.1), recorded together: one die more and one lowest ignored for them all
/// (CR 706.6), each result changed by itself, all of them seen first (CR 706.2b); none are rolled for 0.
#[test]
fn several_dice_are_one_roll() {
    let results = |relics: &[&'static CardDef], faces: &[u8], answers: &[u8], dice: u32| -> (Vec<i32>, Vec<i32>, Vec<i32>) {
        let mut game = game_with(relics, faces, answers);
        let rolls = cantrip_api::Game::roll_dice(&mut cx(&mut game), YOU, 6, dice);
        let told = game.log.iter().filter_map(|r| if let Event::Chose { choice: ChoiceMade::Die(shown), .. } = r.event { Some(shown) } else { None }).collect();
        let recorded = game.log.iter().filter_map(|r| if let Event::DieRolled { result, .. } = r.event { Some(result) } else { None }).collect();
        (rolls.iter().map(|r| r.result).collect(), recorded, told)
    };
    assert_eq!(results(&[], &[2, 5, 6], &[], 3), (vec![2, 5, 6], vec![2, 5, 6], vec![]));
    assert_eq!(results(&[&DICE], &[4, 2, 5, 2], &[], 3).0, [4, 5, 2], "one of the two lowest is ignored");
    assert_eq!(results(&[&DICE, &DICE], &[4, 2, 5, 3], &[], 2).0, [4, 5]);
    assert_eq!(results(&[&SHIFT], &[1, 6], &[0, 1], 2), (vec![1, 7], vec![1, 7], vec![1, 6]), "the second alone is changed");
    assert_eq!(results(&[&DICE], &[4], &[], 0), (vec![], vec![], vec![]));
}

/// "The next time target player would roll one or more dice this turn, instead they roll that many dice plus one and you choose one of
/// those rolls to ignore": the effect's controller, not the roller, is asked, with every die seen; the ignored roll is not recorded.
/// It is one roll of the player named, however many dice, and is used up by it: the next is as it falls. Two such effects each add a
/// die and each ignore one; the lowest that a static ability ignores goes besides. Dice that all show the same ask nothing.
#[test]
fn the_controller_of_a_next_roll_effect_chooses_the_roll_to_ignore() {
    let game = |relics: &[&'static CardDef], effects: usize, faces: &[u8], answers: &[u8]| {
        let mut game = game_with(relics, faces, answers);
        for _ in 0..effects {
            cantrip_api::Game::add_player_effect(&mut cx(&mut game), YOU, ObjectId::NONE, EffectKind::NextRollOneMoreAndIgnoreOne(THEM), Duration::EndOfTurn);
        }
        game
    };
    let six = |cx: &mut Cx, player, dice| -> Vec<i32> { cantrip_api::Game::roll_dice(cx, player, 6, dice).iter().map(|r| r.result).collect() };
    let ignored = |natural| Label::IgnoredRoll { natural };
    let mut unanswered = game(&[], 1, &[5, 2, 5], &[]);
    six(&mut cx(&mut unanswered), THEM, 2);
    assert_eq!(asked(&unanswered), Some(vec![ignored(2), ignored(5)]));
    assert_eq!(unanswered.state.agenda.last().unwrap().pending.as_ref().unwrap().player, YOU);

    let mut once = game(&[], 1, &[4, 5, 2, 3, 6], &[1]);
    let mut run = cx(&mut once);
    assert_eq!(six(&mut run, YOU, 1), [4], "a roll of another player");
    assert_eq!(six(&mut run, THEM, 1), [2], "the 5 is ignored");
    assert_eq!(six(&mut run, THEM, 2), [3, 6], "used up");
    assert_eq!(once.log.iter().filter(|r| matches!(r.event, Event::DieRolled { .. })).count(), 4);

    let mut twice = game(&[], 2, &[1, 6, 3], &[2, 1]);
    assert_eq!(six(&mut cx(&mut twice), THEM, 1), [1], "the 6, then the 3");
    let mut same = game(&[], 1, &[4, 4], &[]);
    assert_eq!(six(&mut cx(&mut same), THEM, 1), [4]);
    assert!(asked(&same).is_none());

    let mut own = game_with(&[&DICE], &[3, 1, 6], &[1]);
    let mut run = cx(&mut own);
    cantrip_api::Game::add_player_effect(&mut run, YOU, ObjectId::NONE, EffectKind::NextRollOneMoreAndIgnoreOne(YOU), Duration::EndOfTurn);
    assert_eq!(six(&mut run, YOU, 1), [3], "the lowest, and the 6 chosen of the other two");
}

/// Each of several players rolls one die at one time (CR 608.2e): the first to decide has seen every die, and the next what the one
/// before made of theirs (CR 101.4b). The rolls are recorded together, with the results they have in the end; nothing is told
/// where nobody can change one.
#[test]
fn dice_rolled_by_each_player_are_all_seen_before_one_is_changed() {
    let told = |game: &Game| -> Vec<(PlayerId, i32)> {
        game.log.iter().filter_map(|r| if let Event::Chose { player, choice: ChoiceMade::Die(shown), .. } = r.event { Some((player, shown)) } else { None }).collect()
    };
    let dice = |game: &Game| -> Vec<(PlayerId, i32)> {
        game.log.iter().filter_map(|r| if let Event::DieRolled { player, result, .. } = r.event { Some((player, result)) } else { None }).collect()
    };
    let mut game = game_with(&[&SHIFT], &[4, 5], &[]);
    cantrip_api::Game::roll_die_each(&mut cx(&mut game), &[YOU, THEM], 6);
    assert!(asked(&game).is_some());
    assert_eq!(told(&game), [(YOU, 4), (THEM, 5)]);
    let mut game = game_with(&[&SHIFT], &[4, 5], &[1]);
    let rolls = cantrip_api::Game::roll_die_each(&mut cx(&mut game), &[YOU, THEM], 6);
    assert_eq!(rolls.iter().map(|r| (r.natural, r.result)).collect::<Vec<_>>(), [(4, 5), (5, 5)]);
    assert_eq!(told(&game), [(YOU, 4), (THEM, 5), (YOU, 5)]);
    assert_eq!(dice(&game), [(YOU, 5), (THEM, 5)]);
    let mut game = game_with(&[], &[4, 5], &[]);
    cantrip_api::Game::roll_die_each(&mut cx(&mut game), &[YOU, THEM], 6);
    assert!(told(&game).is_empty());
}

/// Two players' effects about one roll have them choose in turn order (CR 101.4), whichever effect was made first; where several
/// players roll one die each, every die is rolled and told before the first choice.
#[test]
fn rolls_are_ignored_in_turn_order_with_every_die_seen() {
    let effect = |game: &mut Game, by: PlayerId, roller: PlayerId| {
        cantrip_api::Game::add_player_effect(&mut cx(game), by, ObjectId::NONE, EffectKind::NextRollOneMoreAndIgnoreOne(roller), Duration::EndOfTurn);
    };
    let asked_of = |game: &Game| game.state.agenda.last().unwrap().pending.as_ref().unwrap().player;
    let first = |game: &Game| game.state.apnap().next().unwrap();

    let mut game = game_with(&[], &[1, 6, 3], &[]);
    let active = first(&game);
    let other = if active == YOU { THEM } else { YOU };
    effect(&mut game, other, YOU);
    effect(&mut game, active, YOU);
    cantrip_api::Game::roll_dice(&mut cx(&mut game), YOU, 6, 1);
    assert_eq!(asked_of(&game), active);

    let mut game = game_with(&[], &[1, 6, 3], &[]);
    effect(&mut game, active, YOU);
    cantrip_api::Game::roll_die_each(&mut cx(&mut game), &[YOU, THEM], 6);
    assert_eq!(asked_of(&game), active);
    let told: Vec<(PlayerId, i32)> =
        game.log.iter().filter_map(|r| if let Event::Chose { player, choice: ChoiceMade::Die(shown), .. } = r.event { Some((player, shown)) } else { None }).collect();
    assert_eq!(told, [(YOU, 1), (YOU, 6), (THEM, 3)]);

    let mut game = game_with(&[], &[1, 6, 3], &[1]);
    effect(&mut game, active, YOU);
    let rolls = cantrip_api::Game::roll_die_each(&mut cx(&mut game), &[YOU, THEM], 6);
    assert_eq!(rolls.iter().map(|r| r.natural).collect::<Vec<_>>(), [1, 3]);
}
