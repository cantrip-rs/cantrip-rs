//! "For each opponent, choose target ... that player controls" (`TargetSpec::EACH_OPPONENT` with a `min` of 1), alone on a spell or a
//! triggered ability: each opponent's slot is judged for that opponent, and one with nothing to choose from leaves no legal announcement
//! (CR 601.2c) or removes the ability from the stack (CR 603.3d).
use crate::actions::priority_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const SECOND: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);

static STONE: CardDef = CardDef { name: "Each Opponent Test Stone", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

fn permanent_of_the_slots_opponent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield) && Some(q.obj(id).controller) == q.slot_opponent())
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// {0} sorcery: "For each opponent, choose target permanent that player controls."
static REQUIRED: CardDef = CardDef {
    name: "Each Opponent Test Required",
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[target(permanent_of_the_slots_opponent).between(1, TargetSpec::EACH_OPPONENT)], nothing),
    ..CardDef::BLANK
};

/// {0} sorcery: "For each opponent, choose up to one target permanent that player controls."
static UP_TO_ONE: CardDef = CardDef {
    name: "Each Opponent Test Up To One",
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[target(permanent_of_the_slots_opponent).between(0, TargetSpec::EACH_OPPONENT)], nothing),
    ..CardDef::BLANK
};

/// {0} artifact: "When this enters, for each opponent, choose target permanent that player controls."
static ENTERING: CardDef = CardDef {
    name: "Each Opponent Test Entering",
    has_cost: true,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(cantrip_mechanics::triggers::THIS_ENTERS, nothing, "When this enters, for each opponent, choose target permanent that player controls.")
        .targets(&[target(permanent_of_the_slots_opponent).between(1, TargetSpec::EACH_OPPONENT)])],
    ..CardDef::BLANK
};

/// Your main phase of a three-player game where each of `controllers` has a permanent, and `spell` in your hand.
fn game(spell: &'static CardDef, controllers: &[PlayerId]) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&STONE, &REQUIRED, &UP_TO_ONE, &ENTERING])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&STONE); 20]; 3], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let mut put = |def: &'static CardDef, owner: PlayerId, zone: Zone| {
        let id = g.state.push_obj(Obj::new(table.id_of(def), owner, zone));
        g.state.zone_push(zone, id);
        id
    };
    for &controller in controllers {
        put(&STONE, controller, Zone::BATTLEFIELD);
    }
    let card = put(spell, YOU, Zone::hand(YOU));
    (g, card)
}

/// Whether `spell` may be cast in that game.
fn castable(spell: &'static CardDef, controllers: &[PlayerId]) -> bool {
    let (mut g, card) = game(spell, controllers);
    let cx = &mut Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    priority_options(cx, YOU).iter().any(|option| option.source == Some(card))
}

#[test]
fn a_required_target_for_each_opponent_needs_one_for_every_opponent() {
    assert!(castable(&REQUIRED, &[SECOND, THIRD]));
    assert!(!castable(&REQUIRED, &[YOU, SECOND]), "the third player controls nothing to choose");
    assert!(!castable(&REQUIRED, &[YOU]));
}

#[test]
fn up_to_one_target_for_each_opponent_needs_none() {
    assert!(castable(&UP_TO_ONE, &[SECOND]));
    assert!(castable(&UP_TO_ONE, &[]));
}

/// The first question asked in that game after `ENTERING` was cast and every player passed.
fn asked_as_it_enters(controllers: &[PlayerId]) -> (Game, RequestKind) {
    let (mut g, card) = game(&ENTERING, controllers);
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.source == Some(card)).expect("the artifact is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        if !matches!(r.kind, RequestKind::Priority { .. }) || g.state.stack.is_empty() {
            return (g, r.kind);
        }
        g.answer(r.id, r.player, Answer::Pass).unwrap();
    }
}

#[test]
fn a_trigger_with_no_target_for_one_opponent_is_removed_before_any_is_asked_for() {
    let (_, asked) = asked_as_it_enters(&[SECOND, SECOND, THIRD, THIRD]);
    assert!(matches!(asked, RequestKind::ChooseTarget { .. }), "{asked:?}");
    // The second player's slot comes first and has two to choose from, but the third player's has none.
    let (g, asked) = asked_as_it_enters(&[SECOND, SECOND]);
    assert!(matches!(asked, RequestKind::Priority { .. }), "{asked:?}");
    assert!(g.state.stack.is_empty());
}
