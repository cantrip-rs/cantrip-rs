//! "Reveal the first card you draw each turn" (`PlayRule::RevealFirstDraw`, CR 121.2, 701.20a): once a turn, the
//! controller's draw alone, shown until the ability the reveal triggered leaves the stack.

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
/// An ability about a card drawn, of a card that reveals nothing.
static WATCHER: CardDef = CardDef {
    name: "Watches draws",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(when_asked(EventMask::DREW, any_creature), nothing, "Whenever a player draws a creature card, nothing.")],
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
    let cards = Box::leak(Box::new(CardTable::new([&ETCHINGS, &WATCHER, &BEAR, &ROCK])));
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

/// An ability that triggers on a draw and is about the card, of a card that reveals nothing, shows nobody the card.
#[test]
fn an_ability_about_a_card_drawn_does_not_reveal_it() {
    let mut game = game(&[&WATCHER], &[&BEAR]);
    ops::draw(&mut cx(&mut game), YOU);
    assert_eq!(game.state.triggers.len(), 1);
    assert!(game.revealed_in_hidden_zones().is_empty());
}
