//! Mana for "an Assassin spell or a spell that has freerunning" (CR 106.6, 702.173a; Brotherhood Headquarters), over test cards: a
//! spell has freerunning printed on it or given to it, whether or not its freerunning cost may be paid now, and a face-down spell has
//! none of its card's (CR 708.2). No player is dealt damage here, so no freerunning cost may be paid. The guess whether the mana
//! covers a cast (`looks_payable`) says what the payment does.

use cantrip_api::*;
use cantrip_mechanics::{freerunning, morph, targets};
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const TWO: ManaCost = ManaCost { generic: 2, ..ManaCost::ZERO };

static FILLER: CardDef = CardDef { name: "Freerunning Mana Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// A creature spell without freerunning.
static BEAR: CardDef = CardDef {
    name: "Freerunning Mana Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    cost: TWO,
    has_cost: true,
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};
/// One with it, and morph.
static RUNNER: CardDef = CardDef {
    name: "Freerunning Mana Test Runner",
    ways: &[freerunning::way(mana("{1}"), "Freerunning {1}"), morph::way(Cost::mana(TWO), "Morph {2}")],
    text: "Freerunning {1}\nMorph {2}",
    ..BEAR
};
/// One without it, and with assist.
static ASSISTED: CardDef = CardDef { name: "Freerunning Mana Test Assisted", pay_with: PayWith { assist: true, ..PayWith::NONE }, text: "Assist", ..BEAR };

fn your_creature_spells(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.chars(spell).is(CardType::Creature)
}
/// "Creature spells you cast have freerunning {1}."
static GIVER: CardDef = CardDef {
    name: "Freerunning Mana Test Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    spell_alternatives: &[freerunning::granted(your_creature_spells, mana("{1}"), "Freerunning {1}")],
    ..CardDef::BLANK
};

/// Your main phase: `giver`'s GIVER on the battlefield, if anyone's, and three mana for Assassins and freerunning in `payer`'s pool.
fn game(giver: Option<PlayerId>, payer: PlayerId) -> RulesGame {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &RUNNER, &ASSISTED, &GIVER])));
    let deck = || vec![cards.id_of(&FILLER); 20];
    let mut g = RulesGame::new(cards, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    g.verify = true;
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    // No card in their hand, which might be one that makes a mana to assist with.
    for id in g.state.zone(Zone::hand(THEM)).to_vec() {
        g.state.zone_remove(Zone::hand(THEM), id);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
        t.number = 1;
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let restriction = ManaRestriction::Subtypes(SubtypeSpells::of(Subtype::Assassin).or_freerunning_spells().or_abilities());
    let source = g.state.zone(Zone::library(payer))[0];
    g.state.add_mana(payer, Mana::C, 3, source, Some(restriction), ManaLasts::Step, false);
    if let Some(player) = giver {
        put(&mut g, &GIVER, player, Zone::BATTLEFIELD);
    }
    g
}

fn put(g: &mut RulesGame, def: &'static CardDef, player: PlayerId, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), player, zone));
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}

fn next(g: &mut RulesGame) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// The casts of `card` offered now.
fn casts(g: &mut RulesGame, card: ObjectId) -> Vec<ActionOption> {
    let RequestKind::Priority { options } = next(g).kind else { panic!("priority") };
    options.into_iter().filter(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).collect()
}

fn looks_payable(g: &RulesGame, cast: &ActionOption) -> bool {
    cantrip_rules::looks_payable(&cantrip_rules::Advice::new(g), YOU, cast)
}

/// Whether the mana pays for `def` cast by its way `way` (0: for its mana cost), as the guess says before it.
fn pays(giver: Option<PlayerId>, def: &'static CardDef, way: u8) -> bool {
    let mut g = game(giver, YOU);
    let card = put(&mut g, def, YOU, Zone::hand(YOU));
    let offered = casts(&mut g, card);
    let cast = offered.iter().find(|o| o.paid_by.is_none() && o.index == way).unwrap_or_else(|| panic!("way {way} among {offered:?}")).clone();
    let looks = looks_payable(&g, &cast);
    let r = next(&mut g);
    g.answer(r.id, r.player, Answer::Act(Action::of(&cast))).expect("a legal answer");
    let paid = loop {
        let r = next(&mut g);
        let options = match &r.kind {
            RequestKind::PayCosts { options, .. } => options,
            RequestKind::Priority { .. } => break !g.state.stack.is_empty(),
            other => panic!("unexpected {other:?}"),
        };
        let Some(pay) = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)) else { break false };
        let answer = Answer::Act(Action::of(pay));
        g.answer(r.id, r.player, answer).expect("a legal answer");
    };
    assert_eq!(looks, paid, "the guess and the payment, {} by way {way}", def.name);
    paid
}

/// Its own, though its cost may not be paid now: the spell with freerunning is paid for as it is cast for its mana cost (the ruling of
/// 2024-07-05), and one without it isn't.
#[test]
fn a_spell_that_prints_freerunning_is_paid_for_whatever_it_is_cast_for() {
    assert!(pays(None, &RUNNER, 0));
    assert!(!pays(None, &BEAR, 0));
}

/// CR 708.2: a face-down spell, cast by the Runner's second way, has no text of its card's.
#[test]
fn a_face_down_spell_has_no_freerunning_of_its_own() {
    assert!(!pays(None, &RUNNER, 2));
}

/// Given it, the spell has it though its cost may not be paid now; another player's permanent gives it only to that player's spells.
#[test]
fn a_spell_given_freerunning_has_it_before_its_cost_may_be_paid() {
    let mut g = game(Some(YOU), YOU);
    let bear = put(&mut g, &BEAR, YOU, Zone::hand(YOU));
    assert!(casts(&mut g, bear).iter().all(|o| o.paid_by.is_none()), "no player was dealt combat damage this turn");
    assert!(pays(Some(YOU), &BEAR, 0));
    assert!(!pays(Some(THEM), &BEAR, 0));
    // It is an ability of the spell, on the stack: "spells with no abilities" doesn't find it.
    for giver in [Some(YOU), None] {
        let mut g = game(giver, YOU);
        g.state.add_mana(YOU, Mana::C, 2, ObjectId::NONE, None, ManaLasts::Step, false);
        let bear = put(&mut g, &BEAR, YOU, Zone::hand(YOU));
        let cast = casts(&mut g, bear).remove(0);
        let r = next(&mut g);
        g.answer(r.id, r.player, Answer::Act(Action::of(&cast))).expect("a legal answer");
        while let RequestKind::PayCosts { options, .. } = next(&mut g).kind {
            let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("the pool pays");
            let r = next(&mut g);
            g.answer(r.id, r.player, Answer::Act(Action::of(pay))).expect("a legal answer");
        }
        let spell = g.state.stack.last().expect("the Bear is cast").object;
        assert_eq!(targets::has_no_abilities(&g, spell), giver.is_none());
    }
}

/// CR 702.132a: who assists pays for the caster's spell, which has what is given to the caster's spells and not to theirs.
#[test]
fn who_assists_with_a_spell_pays_for_the_casters() {
    for (giver, looks) in [(None, false), (Some(YOU), true), (Some(THEM), false)] {
        let mut g = game(giver, THEM);
        let card = put(&mut g, &ASSISTED, YOU, Zone::hand(YOU));
        let cast = casts(&mut g, card).remove(0);
        assert_eq!(looks_payable(&g, &cast), looks, "{giver:?}");
    }
}
