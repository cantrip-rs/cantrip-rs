//! A proliferate is an event replacement effects apply to (CR 701.34a, 614.1a): "if you would proliferate, proliferate twice
//! instead" (Tekuthal, Inquiry Dominus) makes two whole proliferates of one, each with its own choice, and each a proliferate
//! that meets the effects that have not yet had their opportunity at the one it replaced (CR 614.5) - so two such effects make
//! four. Each proliferate carried out is recorded (`Event::Proliferated`), one in which nothing was chosen included.

use crate::Game;
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn you_would_proliferate(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Proliferate(p) if p.player == asker.controller)
}

fn instead(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Proliferate(p) = proposal {
        p.replaced = true;
    }
}

/// "If you would proliferate, proliferate twice instead." (Tekuthal, Inquiry Dominus)
static DOUBLER: CardDef = CardDef {
    name: "Doubler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Proliferate, you_would_proliferate, instead, "proliferates twice instead").proliferates(2)],
    ..CardDef::BLANK
};

/// The same effect printed on another card: not identical to the first under the owner's ruling (RX-12).
static OTHER_DOUBLER: CardDef = CardDef {
    name: "Other Doubler",
    types: TypeSet::of(&[CardType::Artifact]),
    replacements: &[replacement(ReplacementKind::Proliferate, you_would_proliferate, instead, "proliferates twice instead").proliferates(2)],
    ..CardDef::BLANK
};

/// A permanent to put counters on.
static ROCK: CardDef = CardDef { name: "Rock", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

/// "Proliferate."
static PROLIFERATE: CardDef = CardDef {
    name: "Proliferate",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[], proliferate_once),
    ..CardDef::BLANK
};

fn proliferate_once(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

fn put(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), controller, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

/// The first player's "Proliferate" about to resolve in their main phase, with `mine` and `theirs` on the battlefield and a
/// Rock of theirs, with a +1/+1 counter where `counter`.
fn game(mine: &[&'static CardDef], theirs: &[&'static CardDef], counter: bool) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&DOUBLER, &OTHER_DOUBLER, &ROCK, &PROLIFERATE])));
    let mut g = Game::new(table, &crate::Setup { decks: vec![Vec::new(); 2], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    for player in [ME, THEM] {
        g.state.update_player(player, |p| p.drew_from_empty = false);
    }
    g.state.update_turn(|t| {
        t.active = ME;
        t.priority = ME;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    for &def in mine {
        put(&mut g, def, ME);
    }
    for &def in theirs {
        put(&mut g, def, THEM);
    }
    let rock = put(&mut g, &ROCK, ME);
    if counter {
        let mut cx = crate::Cx { g: &mut g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::counters::put(&mut cx, rock, CounterKind::PlusOne, 1, ME, crate::counters::How::Effect);
    }
    let card = g.cards.id_of(&PROLIFERATE);
    let spell = g.state.push_obj(Obj::new(card, ME, Zone::STACK));
    g.state.zone_push(Zone::STACK, spell);
    g.state.stack_push(crate::actions::stack_item(StackKind::Spell, spell, AbilityRef::spell(card), ME, &[]));
    let serial = g.state.stack.last().expect("the spell").serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    (g, rock)
}

/// What a resolution of "Proliferate" did, answered with `choices` in turn - the Rock chosen, or nothing - and every question
/// ordering the effects with the first.
#[derive(Debug, PartialEq, Eq)]
struct Done {
    /// The proliferates' questions (CR 701.34a).
    chosen: usize,
    /// The questions ordering the effects (CR 616.1).
    ordered: usize,
    /// The proliferates recorded.
    proliferated: usize,
    /// The Rock's +1/+1 counters.
    counters: i32,
}

fn resolve(g: &mut Game, rock: ObjectId, choices: &[bool]) -> Done {
    let (mut chosen, mut ordered) = (0, 0);
    loop {
        g.run();
        let request = g.pending().cloned().expect("a question");
        let answer = match request.kind {
            RequestKind::ChooseTarget { .. } => {
                let pick = choices[chosen];
                chosen += 1;
                Answer::Targets(if pick { vec![Target::Object(rock)] } else { Vec::new() })
            }
            RequestKind::ChooseReplacement { .. } => {
                ordered += 1;
                Answer::Index(0)
            }
            RequestKind::Priority { .. } => break,
            other => panic!("asked {other:?}"),
        };
        g.answer(request.id, request.player, answer).expect("a legal answer");
    }
    let proliferated = g.log.iter().filter(|r| matches!(r.event, Event::Proliferated { player: ME })).count();
    let others = g.log.iter().filter(|r| matches!(r.event, Event::Proliferated { player } if player != ME)).count();
    assert_eq!(others, 0, "only the first player proliferated");
    Done { chosen, ordered, proliferated, counters: g.state.obj(rock).counters(CounterKind::PlusOne) }
}

/// CR 701.34a: with no effect in the way, one proliferate, one question, one counter more, recorded once.
#[test]
fn a_proliferate_is_one_proliferate() {
    let (mut g, rock) = game(&[], &[], true);
    assert_eq!(resolve(&mut g, rock, &[true]), Done { chosen: 1, ordered: 0, proliferated: 1, counters: 2 });
}

/// CR 614.1a, 614.6: "proliferate twice instead" replaces the proliferate with two, each its own question: the Rock chosen in
/// both gets two counters, and two proliferates are recorded, not three.
#[test]
fn one_doubler_makes_two_proliferates() {
    let (mut g, rock) = game(&[&DOUBLER], &[], true);
    assert_eq!(resolve(&mut g, rock, &[true, true]), Done { chosen: 2, ordered: 0, proliferated: 2, counters: 3 });
}

/// CR 701.34a: each of the two is a whole proliferate with its own choice: the Rock chosen in the first and not the second
/// gets one counter.
#[test]
fn each_proliferate_made_instead_has_its_own_choice() {
    let (mut g, rock) = game(&[&DOUBLER], &[], true);
    assert_eq!(resolve(&mut g, rock, &[true, false]), Done { chosen: 2, ordered: 0, proliferated: 2, counters: 2 });
    let (mut g, rock) = game(&[&DOUBLER], &[], true);
    assert_eq!(resolve(&mut g, rock, &[false, true]), Done { chosen: 2, ordered: 0, proliferated: 2, counters: 2 });
}

/// CR 614.5 (Thought Reflection's 2020-08-07 ruling, the same for draws): each doubler applies once to each proliferate it
/// has not yet applied to, and the second has had no opportunity at either of the two the first makes: four proliferates.
/// The two are copies of one effect, so their order is never asked (RX-12).
#[test]
fn two_doublers_make_four_proliferates_unasked() {
    let (mut g, rock) = game(&[&DOUBLER, &DOUBLER], &[], true);
    assert_eq!(resolve(&mut g, rock, &[true; 4]), Done { chosen: 4, ordered: 0, proliferated: 4, counters: 5 });
}

/// CR 616.1: the same effect printed on two cards is two effects whose order the player chooses (RX-12 stacks only copies of
/// one): asked once, at the first proliferate, and still four proliferates.
#[test]
fn two_different_doublers_are_ordered_and_make_four() {
    let (mut g, rock) = game(&[&DOUBLER, &OTHER_DOUBLER], &[], true);
    assert_eq!(resolve(&mut g, rock, &[true; 4]), Done { chosen: 4, ordered: 1, proliferated: 4, counters: 5 });
}

/// "If you would proliferate": an opponent's doubler does not double the first player's proliferate.
#[test]
fn an_opponents_doubler_does_not_double_yours() {
    let (mut g, rock) = game(&[], &[&DOUBLER], true);
    assert_eq!(resolve(&mut g, rock, &[true]), Done { chosen: 1, ordered: 0, proliferated: 1, counters: 2 });
}

/// The ruling: "whenever you proliferate" triggers even if nothing was chosen - a proliferate in which nothing is chosen, and
/// one with nothing to choose (no question asked), are each recorded.
#[test]
fn a_proliferate_choosing_nothing_is_still_recorded() {
    let (mut g, rock) = game(&[], &[], true);
    assert_eq!(resolve(&mut g, rock, &[false]), Done { chosen: 1, ordered: 0, proliferated: 1, counters: 1 });
    let (mut g, rock) = game(&[], &[], false);
    assert_eq!(resolve(&mut g, rock, &[]), Done { chosen: 0, ordered: 0, proliferated: 1, counters: 0 });
    let (mut g, rock) = game(&[&DOUBLER], &[], false);
    assert_eq!(resolve(&mut g, rock, &[]), Done { chosen: 0, ordered: 0, proliferated: 2, counters: 0 });
}
