//! Two instances of amplify on one permanent (CR 702.38b), over test cards: no printed card has two, and none gives one. The rest of
//! the rule is in the scenarios of its cards.

use cantrip_api::*;
use cantrip_mechanics::amplify;
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

/// "Amplify 1, amplify 3."
fn twice(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    amplify::enters::<1>(g, entering)?;
    amplify::enters::<3>(g, entering)
}

static BEAST: CardDef = CardDef {
    name: "Amplify Test Beast",
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Beast]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};
static TWICE: CardDef = CardDef { name: "Amplify Test Twice", enters: Some(twice), ..BEAST };
static FILLER: CardDef = CardDef { name: "Amplify Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// "Put all creature cards with amplify from your hand onto the battlefield" (here: all but the plain Beasts).
fn put_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let rows: Vec<_> = hand.into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).name != BEAST.name).map(|id| (id, you, false, you)).collect();
    g.put_all_onto_battlefield_by(&rows, &[]).map(|_| ())
}
static PUT: CardDef =
    CardDef { name: "Amplify Test Put", types: TypeSet::of(&[CardType::Sorcery]), cost: ManaCost::ZERO, has_cost: true, spell: spell(&[], put_them), ..CardDef::BLANK };

/// The names each question let the player reveal, and the +1/+1 counters on what entered, by name, with `hand` in the hand and the
/// sorcery cast: every card that can be revealed is.
fn entered(hand: &[&'static CardDef]) -> (Vec<Vec<&'static str>>, Vec<(&'static str, i32)>) {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAST, &TWICE, &PUT])));
    let deck = || vec![cards.id_of(&FILLER); 20];
    let mut g = RulesGame::new(cards, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    g.verify = true;
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    for card in hand.iter().copied().chain([&PUT]) {
        let id = g.state.push_obj(Obj::new(cards.id_of(card), YOU, Zone::hand(YOU)));
        g.state.zone_push(Zone::hand(YOU), id);
    }
    g.state.see_statics();
    let name = |g: &RulesGame, id: ObjectId| cards.get(g.state.obj(id).card).name;
    let mut asked = Vec::new();
    let mut cast = false;
    for _ in 0..20 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let reply = match &r.kind {
            RequestKind::ChooseCards { purpose: Purpose::Reveal, cards, rule, .. } => {
                let eligible: Vec<_> = cards.iter().copied().filter(|&id| rule.listed_card(id)).collect();
                let mut names: Vec<_> = eligible.iter().map(|&id| name(&g, id)).collect();
                names.sort_unstable();
                asked.push(names);
                Answer::Cards(eligible)
            }
            RequestKind::Priority { options } if !cast => {
                cast = true;
                let put = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source.is_some_and(|id| name(&g, id) == PUT.name));
                Answer::Act(Action::of(put.expect("the sorcery can be cast")))
            }
            RequestKind::PayCosts { options, .. } => {
                Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("it costs nothing")))
            }
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(r.id, r.player, reply).expect("a legal answer");
    }
    let mut there: Vec<_> = g.state.battlefield().iter().map(|&id| (name(&g, id), g.state.obj(id).counters(CounterKind::PlusOne))).collect();
    there.sort_unstable();
    (asked, there)
}

/// Each instance works separately (CR 702.38b), so the second may reveal the card the first did: 1 + 3 for the one Beast.
#[test]
fn each_instance_may_reveal_the_same_card() {
    assert_eq!(entered(&[&TWICE, &BEAST]), (vec![vec![BEAST.name]; 2], vec![(TWICE.name, 4)]));
}
