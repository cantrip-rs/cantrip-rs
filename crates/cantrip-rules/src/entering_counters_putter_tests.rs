//! The counters a permanent enters with that a player other than its controller puts on it (CR 122.6a, 702.104a: tribute's
//! chosen opponent, `Entering::counters_by_another`): whose they are to what watches counters being put and to what replaces
//! them, and what the permanent keeps when none are left. Over test cards: a creature that has an opponent put two +1/+1
//! counters on it as it enters, as a card and as a token, watchers with "whenever you put one or more counters on a permanent",
//! an enchantment that doubles what its controller would put, one that quarters what an opponent would, and two about counters put
//! on a permanent its controller controls, whoever puts them.

use crate::actions::stack_item;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// "Whenever you put one or more counters on a permanent" (CR 122.6): the putter is the watcher's controller.
fn you_put(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, by, .. } if *by == me.controller => Fired::about(Target::Object(*object)),
        _ => None,
    }
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static WATCHER: CardDef = CardDef {
    name: "Entering Putter Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(when_asked(EventMask::COUNTERS, you_put), nothing, "Whenever you put one or more counters on a permanent, do nothing.")
        .once_per_batch()],
    ..CardDef::BLANK
};

/// "If you would put one or more counters on a permanent, put twice that many instead": keyed to the putter, never to the
/// permanent's controller.
fn you_would_put(_: &dyn Query, me: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(c) if c.effect && c.putter == me.controller)
}

fn twice(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Counters(c) = proposal {
        for n in &mut c.counts {
            *n *= 2;
        }
    }
}

static DOUBLER: CardDef = CardDef {
    name: "Entering Putter Doubler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, you_would_put, twice, "put twice the counters you would put")],
    ..CardDef::BLANK
};

/// "If an opponent would put one or more counters on a permanent, put a quarter of that many instead, rounded down": what leaves
/// none of a few (Vorinclex, Monstrous Raider's kind halves them).
fn an_opponent_would_put(_: &dyn Query, me: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(c) if c.effect && c.putter != me.controller)
}

fn quarter(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Counters(c) = proposal {
        for n in &mut c.counts {
            *n /= 4;
        }
    }
}

static QUARTERER: CardDef = CardDef {
    name: "Entering Putter Quarterer",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, an_opponent_would_put, quarter, "put a quarter of the counters an opponent would put")],
    ..CardDef::BLANK
};

/// "If one or more counters would be put on a permanent you control": whoever puts them.
fn put_on_yours(_: &dyn Query, me: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(c) if c.controller == me.controller)
}

fn one_more(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Counters(c) = proposal {
        c.counts[CounterKind::PlusOne as usize] += 1;
    }
}

/// "... that many plus one are put on it instead" (Hardened Scales's kind).
static ADDER: CardDef = CardDef {
    name: "Entering Counter Adder",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, put_on_yours, one_more, "put one more counter on it")],
    ..CardDef::BLANK
};

/// "... twice that many are put on it instead" (Corpsejack Menace's kind).
static MENACE: CardDef = CardDef {
    name: "Entering Counter Menace",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, put_on_yours, twice, "put twice the counters on it")],
    ..CardDef::BLANK
};

const PAID: u8 = 0;
const UNPAID: u8 = 1;

/// "As this creature enters, an opponent puts two +1/+1 counters on it", which it keeps as PAID, or as UNPAID if it enters with
/// none of them.
fn an_opponent_puts_two(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    let card = g.card_id(&TRIBUTARY);
    let by = g.state().opponents(entering.controller).next().expect("an opponent");
    let mut counts = [0; CounterKind::COUNT];
    counts[CounterKind::PlusOne as usize] = 2;
    entering.counters[CounterKind::PlusOne as usize] += 2;
    entering.chosen_option = Some(ChosenOption { card, index: PAID });
    entering.counters_by_another = Some(CountersByAnother { by, counts, if_none: Some(ChosenOption { card, index: UNPAID }) });
    Ok(())
}

static TRIBUTARY: CardDef = CardDef {
    name: "Entering Putter Tributary",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    enters: Some(an_opponent_puts_two),
    labels: &["paid", "unpaid"],
    ..CardDef::BLANK
};

/// The spell resolving: whose effect it is, of YOU's.
static SPELL: CardDef = CardDef { name: "Entering Putter Spell", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], nothing), ..CardDef::BLANK };

fn game() -> Game {
    game_of(2)
}

fn game_of(players: usize) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&WATCHER, &DOUBLER, &QUARTERER, &ADDER, &MENACE, &TRIBUTARY, &SPELL])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(); players], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g
}

fn put(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), controller, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

/// YOU's spell put on the stack and resolving: the frame a resolving effect's card code runs in (`Cx::doer` is YOU).
fn resolving(g: &mut Game) -> usize {
    let card = g.cards.id_of(&SPELL);
    let spell = g.state.push_obj(Obj::new(card, YOU, Zone::STACK));
    g.state.zone_push(Zone::STACK, spell);
    let item = stack_item(StackKind::Spell, spell, AbilityRef { card, index: 0 }, YOU, &[]);
    g.state.stack_push(item);
    let serial = g.state.stack.last().expect("the spell").serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    g.state.agenda.len() - 1
}

fn cx(g: &mut Game, frame: usize) -> Cx<'_> {
    Cx { g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The watchers' triggers waiting to be put on the stack, by watcher.
fn fired(g: &Game, watcher: ObjectId) -> usize {
    g.state.triggers.iter().filter(|t| t.source == watcher).count()
}

/// The putters of the counters announced, in order.
fn putters(g: &Game) -> Vec<(ObjectId, i32, PlayerId)> {
    g.log
        .iter()
        .filter_map(|r| match r.event {
            Event::CountersPut { object, amount, by, .. } => Some((object, amount, by)),
            _ => None,
        })
        .collect()
}

/// TRIBUTARY entering under YOU by YOU's resolving spell: a card from YOU's hand given `with` more +1/+1 counters, or a token.
fn enters(g: &mut Game, token: bool, with: i32) -> ObjectId {
    let card = g.cards.id_of(&TRIBUTARY);
    if token {
        let frame = resolving(g);
        return cantrip_api::Game::create_tokens_worded(&mut cx(g, frame), &[(card, YOU)], false, None, Words::NONE).expect("nothing is asked")[0];
    }
    let object = g.state.push_obj(Obj::new(card, YOU, Zone::hand(YOU)));
    g.state.zone_push(Zone::hand(YOU), object);
    let frame = resolving(g);
    let with = [(CounterKind::PlusOne, with)];
    cantrip_api::Game::put_onto_battlefield_with_counters(&mut cx(g, frame), object, YOU, false, &with).expect("nothing is asked")
}

/// What the permanent keeps of its own entry.
fn kept(g: &Game, id: ObjectId) -> Option<u8> {
    let text = g.cards.id_of(&TRIBUTARY);
    g.state.chosen_option(Linked { object: id, text, acquired: Acquired::OWN }).map(|c| c.index)
}

/// The counters THEM puts on YOU's entering creature are THEM's: THEM's watcher triggers and YOU's does not, THEM's "if you would
/// put" doubles them and YOU's does not apply. The same for a card and for a token.
#[test]
fn counters_another_player_puts_on_an_entering_permanent_are_that_players() {
    for token in [false, true] {
        for (doubler, amount) in [(None, 2), (Some(YOU), 2), (Some(THEM), 4)] {
            let mut g = game();
            let (mine, theirs) = (put(&mut g, &WATCHER, YOU), put(&mut g, &WATCHER, THEM));
            if let Some(player) = doubler {
                put(&mut g, &DOUBLER, player);
            }
            let id = enters(&mut g, token, 0);
            assert_eq!(putters(&g), vec![(id, amount, THEM)], "token {token}, doubler {doubler:?}");
            assert_eq!(g.state.obj(id).counters(CounterKind::PlusOne), amount);
            assert_eq!((fired(&g, mine), fired(&g, theirs)), (0, 1));
            assert_eq!(kept(&g, id), Some(PAID));
        }
    }
}

/// A permanent entering with counters of its controller's and another player's: each player's are put and replaced as theirs, and
/// it has them all.
#[test]
fn an_entering_permanents_counters_are_each_their_putters() {
    let mut g = game();
    let (mine, theirs) = (put(&mut g, &WATCHER, YOU), put(&mut g, &WATCHER, THEM));
    put(&mut g, &DOUBLER, YOU);
    let id = enters(&mut g, false, 1);
    assert_eq!(putters(&g), vec![(id, 2, YOU), (id, 2, THEM)]);
    assert_eq!(g.state.obj(id).counters(CounterKind::PlusOne), 4);
    assert_eq!((fired(&g, mine), fired(&g, theirs)), (1, 1));
}

/// When a replacement leaves none of the other player's counters, none are put and the permanent keeps `if_none`'s word (CR
/// 702.104b), though it enters with a counter its controller puts on it.
#[test]
fn another_players_counters_all_replaced_away_are_not_put() {
    let mut g = game();
    let (mine, theirs) = (put(&mut g, &WATCHER, YOU), put(&mut g, &WATCHER, THEM));
    put(&mut g, &QUARTERER, YOU);
    let id = enters(&mut g, false, 1);
    assert_eq!(putters(&g), vec![(id, 1, YOU)]);
    assert_eq!(g.state.obj(id).counters(CounterKind::PlusOne), 1);
    assert_eq!((fired(&g, mine), fired(&g, theirs)), (1, 0));
    assert_eq!(kept(&g, id), Some(UNPAID));
}

/// Its entering is one event (CR 614.5), whoever puts the counters: "that many plus one" adds one in all, not one to each
/// player's, two such effects two, and "twice that many" doubles them all. The one more is with those its controller puts, or
/// with the other player's where its controller puts none.
#[test]
fn an_effect_of_counters_whoever_puts_them_applies_once_to_an_entering_permanent() {
    for (with, effects, yours, theirs) in [
        (0, &[&ADDER][..], 0, 3),
        (1, &[&ADDER], 2, 2),
        (1, &[&ADDER, &ADDER], 3, 2),
        (1, &[&MENACE], 2, 4),
    ] {
        let mut g = game();
        for def in effects {
            put(&mut g, def, YOU);
        }
        let id = enters(&mut g, false, with);
        let expected: Vec<_> = [(id, yours, YOU), (id, theirs, THEM)].into_iter().filter(|&(_, n, _)| n > 0).collect();
        assert_eq!(putters(&g), expected, "{with} of its controller's, {} effects", effects.len());
        assert_eq!(g.state.obj(id).counters(CounterKind::PlusOne), yours + theirs);
        assert_eq!(kept(&g, id), Some(PAID));
    }
}

/// "If an opponent would put ..., they put a quarter of that many" is about what each opponent puts, not about them all as one
/// number: of two opponents' two each, none is left of either's.
#[test]
fn an_effect_about_who_puts_them_applies_to_each_players_counters() {
    let mut g = game_of(3);
    put(&mut g, &QUARTERER, PlayerId(2));
    let id = enters(&mut g, false, 2);
    assert_eq!(putters(&g), vec![]);
    assert_eq!(g.state.obj(id).counters(CounterKind::PlusOne), 0);
    assert_eq!(kept(&g, id), Some(UNPAID));
}
