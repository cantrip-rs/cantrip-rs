//! Pairing (CR 702.95b-e), the core's half of soulbond: `Game::pair` makes a pair only of two unpaired creatures on the
//! battlefield under the soulbond ability's controller's control (CR 702.95c-d), and the core breaks it the moment either
//! changes controller, stops being a creature, leaves the battlefield (CR 702.95e) or phases out (CR 702.26f) - in the
//! middle of a resolution as much as anywhere - for good. Over test cards; the soulbond triggers themselves are
//! `soulbond_tests`.

use crate::{Cx, Game, Setup};
use cantrip_api::Game as Rules;
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Pairing test filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static BEAR: CardDef =
    CardDef { name: "Pairing test bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
static ROCK: CardDef = CardDef { name: "Pairing test rock", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

/// "{0}: This becomes an artifact with no other card type until end of turn. Then you gain 1 life if the creature it was
/// paired with is now unpaired": what a resolution reads right after a paired creature stops being a creature.
fn stop_being_a_creature_then_look(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    let me = item.object;
    let partner = g.paired_with(me);
    g.add_effect(me, me, EffectKind::SetTypes(TypeSet::of(&[CardType::Artifact])), Duration::EndOfTurn);
    if partner.is_some_and(|p| g.paired_with(p).is_none()) && g.paired_with(me).is_none() {
        g.gain_life(item.controller, 1);
    }
    Ok(())
}
static SHIFTER: CardDef = CardDef {
    name: "Pairing test shifter",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[ability(Cost::NONE, stop_being_a_creature_then_look, "{0}: This becomes an artifact until end of turn.")],
    ..CardDef::BLANK
};

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(game: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), controller, Zone::BATTLEFIELD));
    let stamp = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = stamp);
    game.state.zone_push(Zone::BATTLEFIELD, id);
    game.state.see_statics();
    id
}

fn game() -> Game {
    let table = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &ROCK, &SHIFTER])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut game = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    game.verify = true;
    game
}

fn pair(game: &mut Game, a: ObjectId, b: ObjectId) -> bool {
    cx(game).pair(a, b, YOU)
}

fn unpaired(game: &Game, ids: &[ObjectId]) -> bool {
    ids.iter().all(|&id| game.paired_with(id).is_none())
}

#[test]
fn two_unpaired_creatures_you_control_become_paired_with_each_other() {
    let mut game = game();
    let (a, b) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
    assert!(unpaired(&game, &[a, b]));
    assert!(pair(&mut game, a, b));
    assert_eq!(game.paired_with(a), Some(b), "paired with the other (CR 702.95b)");
    assert_eq!(game.paired_with(b), Some(a), "and it with this one");
}

#[test]
fn a_creature_is_paired_with_one_other_only() {
    let mut game = game();
    let (a, b, c) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
    assert!(pair(&mut game, a, b));
    assert!(!pair(&mut game, c, a), "a paired creature can't be paired with a third (CR 702.95d)");
    assert!(!pair(&mut game, b, c));
    assert!(!pair(&mut game, a, b), "nor again with its own partner");
    assert_eq!(game.state.pairs.len(), 1);
    assert_eq!(game.paired_with(c), None);
    assert!(!pair(&mut game, c, c), "nor with itself");
}

#[test]
fn neither_becomes_paired_unless_both_are_creatures_on_the_battlefield_under_its_control() {
    let mut game = game();
    let (a, b) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
    let theirs = put(&mut game, &BEAR, THEM);
    let rock = put(&mut game, &ROCK, YOU);
    assert!(!pair(&mut game, a, theirs), "under another player's control (CR 702.95c)");
    assert!(!pair(&mut game, theirs, a));
    assert!(!pair(&mut game, a, rock), "no longer a creature (CR 702.95c)");
    // One that left the battlefield is a new object (CR 400.7), the old one on no battlefield.
    let gone = cx(&mut game).return_to_hand(&[b]);
    assert!(!pair(&mut game, a, b), "no longer on the battlefield (CR 702.95c)");
    assert!(!pair(&mut game, a, gone[0]), "the card in the hand is no creature on the battlefield");
    let c = put(&mut game, &BEAR, YOU);
    cx(&mut game).phase_out(&[c]);
    assert!(!pair(&mut game, a, c), "a phased-out creature is treated as though it does not exist (CR 702.26b)");
    assert!(unpaired(&game, &[a, c]) && game.state.pairs.is_empty());
}

#[test]
fn another_player_gaining_control_of_either_breaks_the_pair_for_good() {
    for stolen in 0..2 {
        let mut game = game();
        let (a, b) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
        assert!(pair(&mut game, a, b));
        let target = [a, b][stolen];
        assert!(cx(&mut game).gain_control(target, target, THEM, Duration::Indefinite));
        assert!(unpaired(&game, &[a, b]), "both are unpaired at once (CR 702.95e)");
        assert!(cx(&mut game).gain_control(target, target, YOU, Duration::Indefinite));
        assert!(unpaired(&game, &[a, b]), "control coming back does not bring the pair back");
        assert!(pair(&mut game, a, b), "both unpaired, they may be paired again");
    }
}

/// One effect taking both creatures of a pair at once (an opponent gaining control of all your creatures): another player
/// has gained control of each, so they are unpaired (CR 702.95e), though one player controls both again - and they stay
/// unpaired as control of both comes back.
#[test]
fn another_player_gaining_control_of_both_at_once_breaks_the_pair() {
    let mut game = game();
    let (a, b) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
    assert!(pair(&mut game, a, b));
    assert_eq!(cx(&mut game).gain_control_of_all(a, &[a, b], THEM, Duration::Indefinite), vec![a, b]);
    assert!(unpaired(&game, &[a, b]), "another player gained control of it and of the creature it's paired with (CR 702.95e)");
    assert_eq!(cx(&mut game).gain_control_of_all(a, &[a, b], YOU, Duration::Indefinite), vec![a, b]);
    assert!(unpaired(&game, &[a, b]), "control of both coming back does not bring the pair back");
}

/// A pair is the two creatures', not their abilities': CR 702.95e ends it on nothing a creature's abilities or copiable
/// values do. One that loses its abilities - soulbond with them - stays paired (Flowering Lumberknot's ruling: "If the
/// creature Flowering Lumberknot is paired with loses soulbond, Flowering Lumberknot will remain paired"), and so does one
/// that becomes a copy of another creature, the same object (CR 707.2).
#[test]
fn a_pair_outlasts_losing_abilities_and_becoming_a_copy() {
    let mut game = game();
    let (a, b) = (put(&mut game, &SHIFTER, YOU), put(&mut game, &BEAR, YOU));
    assert!(pair(&mut game, a, b));
    cx(&mut game).add_effect(a, a, EffectKind::LoseAllAbilities, Duration::Indefinite);
    assert!(game.chars(a).lost_all);
    assert_eq!(game.paired_with(a), Some(b), "it lost its abilities, and is still paired");
    let bear = game.cards.id_of(&BEAR);
    cx(&mut game).become_copy(a, a, Copiable::of(bear), Copiable::of(bear), Duration::Indefinite);
    assert_eq!(game.chars(a).name, BEAR.name);
    assert_eq!(game.paired_with(a), Some(b), "a copy of another creature, still the same object and still paired");
    assert_eq!(game.paired_with(b), Some(a));
}

/// A player leaving a game of three (CR 800.4a): the objects they own leave the game - a paired creature among them leaves
/// the battlefield - and the effects giving them control end, the creatures going back to their owners: either way, a pair
/// is broken (CR 702.95e), the creature left behind unpaired.
#[test]
fn a_player_leaving_the_game_breaks_their_pairs() {
    const THIRD: PlayerId = PlayerId(2);
    let table = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &ROCK, &SHIFTER])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut game = Game::new(table, &Setup { decks: vec![deck.clone(), deck.clone(), deck], ..Default::default() });
    game.verify = true;
    // Their creature and one of yours, both controlled by the third player, paired; and the third player's creature,
    // controlled by you, paired with yours.
    let (theirs, lent) = (put(&mut game, &BEAR, THEM), put(&mut game, &BEAR, YOU));
    assert!(cx(&mut game).gain_control_of_all(theirs, &[theirs, lent], THIRD, Duration::Indefinite).len() == 2);
    assert!(cx(&mut game).pair(theirs, lent, THIRD));
    let (taken, yours) = (put(&mut game, &BEAR, THIRD), put(&mut game, &BEAR, YOU));
    assert!(cx(&mut game).gain_control(taken, taken, YOU, Duration::Indefinite));
    assert!(pair(&mut game, yours, taken));
    assert_eq!(game.state.pairs.len(), 2);
    cx(&mut game).lose_game(THIRD);
    assert!(game.state.player(THIRD).lost && !game.state.is_over());
    assert_eq!(game.state.obj(theirs).controller, THEM, "the effects that gave the third player control ended (CR 800.4a)");
    assert_eq!(game.state.obj(lent).controller, YOU);
    assert!(unpaired(&game, &[theirs, lent]), "each went back to its owner: unpaired (CR 702.95e)");
    assert_eq!(game.paired_with(yours), None, "the creature it was paired with left the game: unpaired (CR 702.95e)");
    assert!(game.state.pairs.is_empty());
}

#[test]
fn stopping_being_a_creature_breaks_the_pair_for_good() {
    let mut game = game();
    let (a, b) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
    let c = put(&mut game, &BEAR, YOU);
    assert!(pair(&mut game, a, b));
    cx(&mut game).add_effect(b, b, EffectKind::SetTypes(TypeSet::of(&[CardType::Artifact])), Duration::Indefinite);
    assert!(!game.chars(b).is(CardType::Creature));
    assert!(unpaired(&game, &[a, b]), "the moment it stops being a creature (CR 702.95e)");
    // It becomes a creature again: still unpaired.
    let ended: Vec<bool> = game.state.effects.iter().map(|e| e.affected != b).collect();
    game.state.effects_keep(&ended);
    assert!(game.chars(b).is(CardType::Creature));
    cx(&mut game).state_changed();
    assert!(unpaired(&game, &[a, b]));
    assert!(pair(&mut game, a, c), "the one left behind may be paired again");
}

#[test]
fn leaving_the_battlefield_breaks_the_pair() {
    let mut game = game();
    let (a, b) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
    assert!(pair(&mut game, a, b));
    let back = cx(&mut game).return_to_hand(&[a]);
    assert!(unpaired(&game, &[a, b]), "the one left behind is unpaired (CR 702.95e)");
    assert!(unpaired(&game, &back));
    assert!(game.state.pairs.is_empty());
}

#[test]
fn phasing_out_breaks_the_pair_and_phasing_in_does_not_mend_it() {
    let mut game = game();
    let (a, b) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
    assert!(pair(&mut game, a, b));
    cx(&mut game).phase_out(&[a]);
    assert!(unpaired(&game, &[a, b]), "a \"for as long as\" that tracks it ends as it phases out (CR 702.26f)");
    assert!(game.state.pairs.is_empty(), "the phased-out creature keeps no pair to phase in with");
}

#[test]
fn a_pair_is_broken_in_the_middle_of_a_resolution_before_it_goes_on() {
    let mut game = game();
    let shifter = put(&mut game, &SHIFTER, YOU);
    let bear = put(&mut game, &BEAR, YOU);
    assert!(pair(&mut game, shifter, bear));
    activate(&mut game, shifter);
    assert!(!game.chars(shifter).is(CardType::Creature));
    assert_eq!(game.state.player(YOU).life, 21, "the resolution read both unpaired right after the type changed");
    assert!(unpaired(&game, &[shifter, bear]));
}

#[test]
fn nothing_paired_is_nothing_kept() {
    let mut game = game();
    let a = put(&mut game, &BEAR, YOU);
    cx(&mut game).return_to_hand(&[a]);
    assert!(game.state.pairs.is_empty());
}

/// Activates `source`'s first ability in your main phase and resolves it.
fn activate(game: &mut Game, source: ObjectId) {
    let main = |game: &Game, request: &Request| {
        request.player == YOU
            && matches!(request.kind, RequestKind::Priority { .. })
            && game.state.stack.is_empty()
            && game.state.turn.active == YOU
            && game.state.turn.step() == Step::PrecombatMain
    };
    let mut activated = false;
    for _ in 0..400 {
        game.run();
        let request = game.pending().cloned().expect("a question");
        if main(game, &request) {
            if activated {
                return;
            }
            let RequestKind::Priority { options, .. } = &request.kind else { unreachable!() };
            let option = options.iter().find(|o| o.source == Some(source) && o.kind == ActionKind::ActivateAbility).expect("the ability");
            game.answer(request.id, YOU, Answer::Act(Action::of(option))).unwrap();
            activated = true;
            continue;
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::OrderTriggers { sources, .. } => Answer::Order((0..sources.len() as u32).collect()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            RequestKind::DeclareAttackers { .. } => Answer::Attack(Vec::new()),
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            other => panic!("unexpected question {other:?}"),
        };
        game.answer(request.id, request.player, answer).unwrap();
    }
    panic!("the ability never resolved");
}
