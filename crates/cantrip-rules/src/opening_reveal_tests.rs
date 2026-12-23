//! "You may reveal this card from your opening hand. If you do, ..." (CR 103.6b): who is asked and when, what the reveal shows
//! and leaves behind, and a "when [event]" delayed ability made about a player (CR 603.7c).
use super::*;
use crate::Setup;
use cantrip_api::Game as Rules;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn nothing(_: &mut dyn Rules, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// A spell cast by the player the ability was made about.
fn that_player_casts(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if q.event_subject() == Target::Player(player) => Fired::about(Target::Object(spell)),
        _ => None,
    }
}

fn watch_each_opponent(g: &mut dyn Rules, card: ObjectId, player: PlayerId) {
    let opponents: Vec<PlayerId> = g.state().opponents(player).collect();
    for opponent in opponents {
        g.delayed_trigger(DelayedWhen::WhenEvent, card, player, AbilityRef::delayed(g.obj(card).card, 0), Target::Player(opponent));
    }
}

static REVEALED: CardDef = CardDef {
    name: "Opening reveal probe",
    types: TypeSet::of(&[CardType::Creature]),
    delayed: &[triggered(when_asked(EventMask::SPELL_CAST, that_player_casts), nothing, "When that player casts a spell, do nothing.")],
    opening_reveal: Some(watch_each_opponent),
    ..CardDef::BLANK
};
/// Gemstone Caverns: beginning the game with it exiles a card from the hand.
static EXILING: CardDef = CardDef {
    name: "Opening reveal exiler",
    types: TypeSet::of(&[CardType::Land]),
    opening_hand: Some(OpeningHandAction { condition: |_, _| true, counter: None, exile_from_hand: 1 }),
    ..CardDef::BLANK
};
static PLAIN: CardDef = CardDef { name: "Opening reveal filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// Three seats, each dealt the seven cards of `hands` (filled up with fillers), at the first question.
fn deal(hands: [&[&'static CardDef]; 3]) -> Game {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&REVEALED, &EXILING, &PLAIN])));
    let deck = |hand: &[&'static CardDef]| (0..12).map(|at| cards.id_of(hand.get(at).copied().unwrap_or(&PLAIN))).collect();
    let mut g = Game::new(cards, &Setup { decks: hands.into_iter().map(deck).collect(), ..Default::default() });
    g.run();
    g
}

/// The opening-hand question being asked: whom, about which card, by its verb.
fn asked(g: &Game) -> Option<(PlayerId, ObjectId, &'static str)> {
    let r = g.pending()?;
    match r.kind {
        RequestKind::May { source, purpose: Purpose::Ask(q) } if g.state.turn.number == 0 => Some((r.player, source, q.verb)),
        _ => None,
    }
}

fn say(g: &mut Game, answer: Answer) {
    let (id, player) = { let r = g.pending().expect("a question"); (r.id, r.player) };
    g.answer(id, player, answer).expect("an answer the opening takes");
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

#[test]
fn each_player_reveals_in_turn_order_before_the_first_turn_and_keeps_the_card() {
    let mut g = deal([&[&EXILING, &REVEALED, &REVEALED], &[], &[&REVEALED]]);
    // Each copy is asked about once (CR 103.6b), and before what would exile one of them.
    let (player, first, verb) = asked(&g).expect("the starting player's first reveal");
    assert_eq!((player, verb), (P0, "RevealFromOpeningHand"));
    say(&mut g, Answer::Yes);
    let (player, second, verb) = asked(&g).expect("their second");
    assert_eq!((player, verb), (P0, "RevealFromOpeningHand"));
    assert_ne!(first, second);
    say(&mut g, Answer::No);
    let (player, land, verb) = asked(&g).expect("then the land that exiles a card");
    assert_eq!((player, verb, g.cards.get(g.state.obj(land).card).name), (P0, "BeginOnBattlefield", EXILING.name));
    say(&mut g, Answer::No);
    let (player, third, verb) = asked(&g).expect("then the next player in turn order who has one");
    assert_eq!((player, verb), (P2, "RevealFromOpeningHand"));
    say(&mut g, Answer::Yes);
    assert!(asked(&g).is_none(), "no card is asked about twice");

    // The revealed cards alone were shown, and stay in their hands.
    let shown: Vec<_> = g.log.iter().filter_map(|r| match r.event { Event::Revealed { player, card } => Some((player, card)), _ => None }).collect();
    assert_eq!(shown, [(P0, first), (P2, third)]);
    assert!(g.state.zone(Zone::hand(P0)).contains(&first) && g.state.zone(Zone::hand(P2)).contains(&third));
    // The revealed card is the source and who revealed it the controller (CR 603.7g), one ability for each opponent.
    let made: Vec<_> = g.state.delayed.iter().map(|d| (d.source, d.controller, d.subject)).collect();
    let about = Target::Player;
    assert_eq!(made, [(first, P0, about(P1)), (first, P0, about(P2)), (third, P2, about(P0)), (third, P2, about(P1))]);
}

#[test]
fn an_ability_about_a_player_waits_for_that_player_and_outlives_its_source() {
    let mut g = deal([&[&REVEALED], &[], &[]]);
    let (_, card, _) = asked(&g).expect("the reveal");
    say(&mut g, Answer::Yes);
    // The card leaves the hand, and turns end: the abilities are no part of it (CR 603.7c).
    ops::move_to(&mut cx(&mut g), card, Zone::graveyard(P0));
    for _ in 0..3 {
        next_turn_taker(&mut g.state, P0);
    }
    assert_eq!(g.state.delayed.len(), 2);
    // Another player's spell triggers nothing; the player's own does, once, and is what the trigger is about.
    let spell = g.state.push_obj(Obj::new(g.cards.id_of(&PLAIN), P1, Zone::STACK));
    let cast = |g: &mut Game, player| cx(g).emit(Event::SpellCast { spell, player, nth: 1, options: 0 });
    cast(&mut g, P0);
    assert!(g.state.triggers.is_empty());
    cast(&mut g, P1);
    cast(&mut g, P1);
    let fired: Vec<_> = g.state.triggers.iter().map(|t| (t.source, t.controller, t.subject)).collect();
    assert_eq!(fired, [(card, P0, Target::Object(spell))]);
    // The one about a player who has left can never trigger.
    assert_eq!(g.state.delayed.iter().map(|d| d.subject).collect::<Vec<_>>(), [Target::Player(P2)]);
    g.state.update_player(P2, |p| p.lost = true);
    next_turn_taker(&mut g.state, P0);
    assert!(g.state.delayed.is_empty());
}
