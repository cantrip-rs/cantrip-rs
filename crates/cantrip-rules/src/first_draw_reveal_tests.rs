//! "Reveal the first card you draw each turn" (`PlayRule::RevealFirstDraw`, CR 121.2, 701.20a): once a turn, the
//! controller's draw alone, shown until the ability the reveal triggered leaves the stack. And "you may reveal" it
//! (`PlayRule::MayRevealFirstDraw`): asked of its controller during that draw for each permanent that says so, though the card is
//! revealed already.

use cantrip_api::*;

use crate::{Cx, Game, Setup, ops};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

fn first_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, card } if *player == me.controller && q.history().drawn(*player) == 0 && q.chars(*card).is(CardType::Creature) => {
            Fired::about(Target::Object(*card))
        }
        _ => None,
    }
}

fn any_creature(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { card, .. } if q.chars(*card).is(CardType::Creature) => Fired::about(Target::Object(*card)),
        _ => None,
    }
}

static ETCHINGS: CardDef = CardDef {
    name: "Reveals the first draw",
    types: TypeSet::of(&[CardType::Enchantment]),
    play_rules: &[PlayRule::RevealFirstDraw],
    abilities: &[triggered(when_asked(EventMask::DREW, first_creature), nothing, "Whenever you reveal a creature card this way, nothing.")],
    ..CardDef::BLANK
};
/// "Reveal the first card you draw on each of your turns" (Keranos, God of Storms).
static ON_YOUR_TURNS: CardDef = CardDef {
    name: "Reveals the first draw on your turns",
    play_rules: &[PlayRule::While(|q, me| q.state().turn.active == me.controller, &[PlayRule::RevealFirstDraw])],
    ..ETCHINGS
};
/// An ability about a card drawn, of a card that reveals nothing.
static WATCHER: CardDef = CardDef {
    name: "Watches draws",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(when_asked(EventMask::DREW, any_creature), nothing, "Whenever a player draws a creature card, nothing.")],
    ..CardDef::BLANK
};
fn draw_two(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    Ok(())
}

static MAY_REVEAL: CardDef = CardDef {
    name: "May reveal the first draw",
    types: TypeSet::of(&[CardType::Enchantment]),
    play_rules: &[PlayRule::MayRevealFirstDraw],
    abilities: &[ability(Cost::NONE, draw_two, "Draw two cards.")],
    ..CardDef::BLANK
};
static BEAR: CardDef = CardDef { name: "First draw bear", types: TypeSet::of(&[CardType::Creature]), ..CardDef::BLANK };
static ROCK: CardDef = CardDef { name: "First draw rock", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None,
        lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(game: &mut Game, def: &'static CardDef, zone: Zone, owner: PlayerId) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), owner, zone));
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

/// Turn 1, with `library` as both players' libraries, the first card on top.
fn game(battlefield: &[&'static CardDef], library: &[&'static CardDef]) -> Game {
    let cards = Box::leak(Box::new(CardTable::new([&ETCHINGS, &ON_YOUR_TURNS, &WATCHER, &MAY_REVEAL, &BEAR, &ROCK])));
    let mut game = Game::new(cards, &Setup { decks: vec![vec![]; 2], ..Setup::default() });
    game.state.update_turn(|t| t.number = 1);
    for def in battlefield {
        put(&mut game, def, Zone::BATTLEFIELD, YOU);
    }
    for player in [YOU, THEM] {
        for def in library {
            put(&mut game, def, Zone::library(player), player);
        }
    }
    game
}

fn revealed(game: &Game) -> Vec<&'static str> {
    game.log
        .iter()
        .filter_map(|r| match r.event {
            Event::Revealed { card, .. } => Some(game.cards.get(game.state.obj(card).card).name),
            _ => None,
        })
        .collect()
}

/// Only the first of several draws is revealed, and before the draw that follows it is made: the reveal is in the history
/// just before its own draw.
#[test]
fn the_first_draw_alone_is_revealed_as_it_is_drawn() {
    let mut game = game(&[&ETCHINGS], &[&ROCK, &BEAR, &BEAR]);
    ops::draw_cards(&mut cx(&mut game), YOU, 3);
    assert_eq!(revealed(&game), [ROCK.name]);
    let at = game.log.iter().position(|r| matches!(r.event, Event::Revealed { .. })).expect("the reveal");
    assert!(matches!(game.log[at + 1].event, Event::Drew { player: YOU, .. }));
    // The rock was the first card, and the creatures were not revealed: nothing triggered.
    assert!(game.state.triggers.is_empty());
}

/// Two such permanents reveal the one card once, and the ability of each triggers.
#[test]
fn two_of_them_reveal_the_card_once_and_both_trigger() {
    let mut game = game(&[&ETCHINGS, &ETCHINGS], &[&BEAR, &BEAR]);
    ops::draw_cards(&mut cx(&mut game), YOU, 2);
    assert_eq!(revealed(&game), [BEAR.name]);
    assert_eq!(game.state.triggers.len(), 2);
}

/// Another player's draws are not "you draw", and a draw before the first turn (an opening hand) is in no turn.
#[test]
fn an_opponents_draw_and_an_opening_hand_are_not_revealed() {
    let mut game = game(&[&ETCHINGS], &[&BEAR, &BEAR]);
    ops::draw(&mut cx(&mut game), THEM);
    assert!(revealed(&game).is_empty());
    game.state.update_turn(|t| t.number = 0);
    ops::draw(&mut cx(&mut game), YOU);
    assert!(revealed(&game).is_empty());
}

/// A permanent that came after the first draw reveals nothing that turn: the next card is not the first drawn (CR 121.2).
#[test]
fn a_later_draw_is_not_the_first_for_a_permanent_that_came_between() {
    let mut game = game(&[], &[&BEAR, &BEAR, &BEAR]);
    ops::draw(&mut cx(&mut game), YOU);
    put(&mut game, &ETCHINGS, Zone::BATTLEFIELD, YOU);
    ops::draw(&mut cx(&mut game), YOU);
    assert!(revealed(&game).is_empty());
    game.state.update_turn(|t| t.number = 3);
    ops::draw(&mut cx(&mut game), YOU);
    assert_eq!(revealed(&game), [BEAR.name]);
}

/// The card stays revealed while the ability it triggered waits and while it is on the stack (CR 701.20a), no longer, and
/// a copy of that ability (CR 707.10) doesn't keep it so.
#[test]
fn the_card_stays_revealed_until_the_ability_leaves_the_stack() {
    let mut game = game(&[&ETCHINGS], &[&BEAR]);
    ops::draw(&mut cx(&mut game), YOU);
    let card = game.state.zone(Zone::hand(YOU))[0];
    assert_eq!(game.revealed_in_hidden_zones(), [card]);
    let waiting = game.state.triggers[0];
    game.state.trigger_remove(0);
    assert!(game.revealed_in_hidden_zones().is_empty());
    for copied in [false, true] {
        let mut on_stack = crate::actions::stack_item(StackKind::Triggered, waiting.source, waiting.ability, YOU, &[]);
        on_stack.subject = waiting.subject;
        on_stack.copied = copied;
        game.state.stack_push(on_stack);
        assert_eq!(game.revealed_in_hidden_zones().contains(&card), !copied);
        game.state.stack_remove(0);
    }
}

/// "Reveal the first card you draw on each of your turns": the first draw of another player's turn is not revealed, that of its
/// controller's is, and stays so while the ability it triggered waits (CR 701.20a).
#[test]
fn the_first_draw_on_each_of_your_turns_is_revealed_on_those_alone() {
    let mut game = game(&[&ON_YOUR_TURNS], &[&BEAR, &BEAR]);
    game.state.update_turn(|t| t.active = THEM);
    ops::draw(&mut cx(&mut game), YOU);
    assert!(revealed(&game).is_empty());
    game.state.update_turn(|t| {
        t.number = 2;
        t.active = YOU;
    });
    let trigger = game.state.triggers.len();
    ops::draw(&mut cx(&mut game), YOU);
    assert_eq!(revealed(&game), [BEAR.name]);
    assert_eq!(game.state.triggers.len(), trigger + 1);
    let card = *game.state.zone(Zone::hand(YOU)).iter().find(|&&id| Target::Object(id) == game.state.triggers[trigger].subject).expect("the card drawn");
    assert!(game.revealed_in_hidden_zones().contains(&card));
}

/// An ability that triggers on a draw and is about the card, of a card that reveals nothing, shows nobody the card.
#[test]
fn an_ability_about_a_card_drawn_does_not_reveal_it() {
    let mut game = game(&[&WATCHER], &[&BEAR]);
    ops::draw(&mut cx(&mut game), YOU);
    assert_eq!(game.state.triggers.len(), 1);
    assert!(game.revealed_in_hidden_zones().is_empty());
}

/// Activates "draw two cards" of the first permanent and answers `reveals` to each question put, which names the player asked.
/// How often a player was asked.
fn draw_two_by_ability(game: &mut Game, reveals: bool) -> usize {
    while !game.state.agenda.is_empty() {
        game.state.frame_remove(0);
    }
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    // The opening hands came from no deck at all.
    for player in [YOU, THEM] {
        game.state.update_player(player, |p| p.drew_from_empty = false);
    }
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::Priority));
    let source = game.state.battlefield()[0];
    game.run();
    let r = game.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(source)).expect("the ability is offered");
    game.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    let mut asked = 0;
    for _ in 0..10 {
        game.run();
        let r = game.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { .. } if game.state.stack.is_empty() => return asked,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::May { .. } => {
                assert_eq!(r.player, YOU);
                let hand = game.state.zone(Zone::hand(YOU)).len();
                assert_eq!(hand, 1, "asked of the first card, before the second is drawn");
                asked += 1;
                if reveals { Answer::Yes } else { Answer::No }
            }
            other => panic!("unexpected {other:?}"),
        };
        game.answer(r.id, r.player, answer).unwrap();
    }
    panic!("the stack did not empty")
}

/// How many permanents' "you may reveal" the player used (`Event::Done`), each a different one.
fn done(game: &Game) -> usize {
    let mut by: Vec<ObjectId> = game.log.iter().filter_map(|r| match r.event { Event::Done { source, player: YOU, .. } => Some(source), _ => None }).collect();
    let all = by.len();
    by.dedup();
    assert_eq!(by.len(), all, "a permanent's rule reveals the card once");
    all
}

/// "You may reveal the first card you draw each turn as you draw it": one question a turn for each permanent that says so, whose
/// yes reveals that card before its draw is in the history and whose no reveals nothing.
#[test]
fn the_first_draw_may_be_revealed_or_kept_hidden() {
    for reveals in [true, false] {
        let mut game = game(&[&MAY_REVEAL, &MAY_REVEAL], &[&ROCK, &BEAR, &BEAR, &BEAR]);
        assert_eq!(draw_two_by_ability(&mut game, reveals), 2, "once for each permanent that says so");
        assert_eq!(revealed(&game), if reveals { vec![ROCK.name; 2] } else { vec![] });
        assert_eq!(done(&game), if reveals { 2 } else { 0 });
        if reveals {
            let at = game.log.iter().rposition(|r| matches!(r.event, Event::Done { .. })).expect("the last reveal");
            assert!(matches!(game.log[at + 1].event, Event::Drew { player: YOU, .. }));
        }
        assert_eq!(draw_two_by_ability_again(&mut game), 0, "a later draw of the turn is not the first");
    }
}

/// The same ability once more in the turn: nobody is asked.
fn draw_two_by_ability_again(game: &mut Game) -> usize {
    let before = game.log.iter().filter(|r| matches!(r.event, Event::Revealed { .. })).count();
    ops::draw_cards(&mut cx(game), YOU, 2);
    game.log.iter().filter(|r| matches!(r.event, Event::Revealed { .. })).count() - before
}

/// A card that must be revealed anyway may be revealed again (CR 701.20c): the player is asked all the same, and only a yes is
/// this permanent's reveal (CR 607.2h).
#[test]
fn a_card_that_is_revealed_already_is_asked_about_too() {
    for reveals in [true, false] {
        let mut game = game(&[&MAY_REVEAL, &ETCHINGS], &[&ROCK, &BEAR]);
        assert_eq!(draw_two_by_ability(&mut game, reveals), 1);
        assert_eq!(revealed(&game), vec![ROCK.name; if reveals { 2 } else { 1 }]);
        assert_eq!(done(&game), usize::from(reveals));
    }
}
