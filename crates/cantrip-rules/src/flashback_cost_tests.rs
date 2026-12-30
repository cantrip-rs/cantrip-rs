//! What changes a flashback cost (CR 702.34a, 601.2f: Catalyst Stone's "flashback costs you pay cost {2} less", Visions of Dread's
//! "this spell costs {X} less to cast this way"), and mana only for spells with flashback or from your graveyard (CR 106.6: Altar of
//! the Lost, Rootcoil Creeper), over test cards: whether a cast is for a flashback cost is read alike by the advice and by the cast
//! itself, whether the card prints flashback or an effect or a permanent gives it.

use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static FILLER: CardDef = CardDef { name: "Flashback Cost Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

const fn way_of(kind: WayKind, cost: Cost, text: &'static str) -> WayDef {
    WayDef { kind, exile_after: true, ..way(cost, ZoneKind::Graveyard, text) }
}

/// A sorcery for {1} with "Flashback {4}".
static PRINTED: CardDef = CardDef {
    name: "Flashback Cost Test Sorcery",
    cost: mana("{1}"),
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], nothing),
    ways: &[way_of(WayKind::Flashback, cost("{4}"), "Flashback {4}")],
    ..CardDef::BLANK
};

/// The same cast from the graveyard for {4} by another rule than flashback, and exiled as it leaves the stack too.
static OTHER_WAY: CardDef = CardDef { name: "Flashback Cost Test Other Way", ways: &[way_of(WayKind::Other, cost("{4}"), "You may cast this card from your graveyard for {4}.")], ..PRINTED };

/// A sorcery for {4} without flashback: what an effect gives it is what it has.
static PLAIN: CardDef = CardDef { name: "Flashback Cost Test Plain", cost: mana("{4}"), ways: &[], ..PRINTED };

/// "This spell costs {3} less to cast this way."
fn less_by_flashback(q: &dyn Query, spell: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if q.casting_for(spell, WayKind::Flashback) { CostDelta::less(3) } else { CostDelta::NONE }
}

static CHEAPER_THIS_WAY: CardDef = CardDef { name: "Flashback Cost Test Cheaper This Way", cost: mana("{5}"), own_cost_changes: &[less_by_flashback], ..PRINTED };

fn never(_: &dyn Query, _: &Asker) -> bool {
    false
}

/// "As long as [something that isn't so], this card has flashback {4}."
static CONDITIONAL: CardDef = CardDef {
    name: "Flashback Cost Test Conditional",
    ways: &[WayDef { condition: Some(never), ..way_of(WayKind::Flashback, cost("{4}"), "Flashback {4}") }],
    ..PRINTED
};

/// "Flashback costs you pay cost {2} less."
fn stone(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if player == q.obj(source).controller && q.casting_for(spell, WayKind::Flashback) => CostDelta::less_of_keyword(2),
        _ => CostDelta::NONE,
    }
}

static STONE: CardDef = CardDef { name: "Flashback Cost Test Stone", cost: mana("{2}"), types: TypeSet::of(&[CardType::Artifact]), cost_changes: &[stone], ..CardDef::BLANK };

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &PRINTED, &OTHER_WAY, &PLAIN, &CHEAPER_THIS_WAY, &CONDITIONAL, &STONE])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g
}

fn put(g: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}

fn float(g: &mut Game, n: u32, restriction: Option<ManaRestriction>) {
    let source = g.state.zone(Zone::library(YOU))[0];
    g.state.add_mana(YOU, Mana::C, n, source, restriction, ManaLasts::Step, false);
}

/// An effect gives the card flashback for its mana cost until end of turn (Snapcaster Mage's).
fn give_flashback(g: &mut Game, card: ObjectId) {
    let mut cx = Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    cantrip_api::Game::allow_play(&mut cx, card, YOU, PlayGrant { expiry: Expiry::EndOfTurn, flashback: true, ..PlayGrant::CAST });
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// The cast of `card` that looks payable with what is floating, as priority offers it.
fn offered(g: &mut Game, card: ObjectId) -> Option<ActionOption> {
    match next(g).kind {
        RequestKind::Priority { options } => options.into_iter().find(|o| crate::actions::looks(g, YOU, o) && o.kind == ActionKind::CastSpell && o.source == Some(card)),
        other => panic!("expected priority, got {other:?}"),
    }
}

/// The mana the cast of `card` takes from a pool of ten, which the least pool that offers it must equal: the advice reckons what
/// the cast pays.
fn paid(def: &'static CardDef, from: Zone, with_stone: bool, given: bool) -> u32 {
    let set_up = |n: u32| {
        let mut g = game();
        let card = put(&mut g, def, from);
        if with_stone {
            put(&mut g, &STONE, Zone::BATTLEFIELD);
        }
        if given {
            give_flashback(&mut g, card);
        }
        float(&mut g, n, None);
        (g, card)
    };
    let least = (0..=10).find(|&n| {
        let (mut g, card) = set_up(n);
        offered(&mut g, card).is_some()
    });
    let (mut g, card) = set_up(10);
    let option = offered(&mut g, card).expect("ten mana casts it");
    let r = next(&mut g);
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    loop {
        let r = next(&mut g);
        let RequestKind::PayCosts { options, .. } = &r.kind else { break };
        let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("the pool pays").clone();
        g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
    }
    let spell = g.state.stack.last().expect("the spell").object;
    assert_eq!(g.state.obj(spell).card, g.cards.id_of(def));
    let paid = 10 - g.state.player(YOU).pool.total();
    assert_eq!(least, Some(paid), "{} is offered with what it costs", def.name);
    paid
}

/// CR 601.2f, 702.34a: what a permanent takes off flashback costs comes off the one the card prints and off one an effect gives it
/// (its mana cost, paid as a flashback cost), and off nothing else: not the mana cost from the hand, nor the cost of another way of
/// casting the card from the graveyard.
#[test]
fn a_change_of_flashback_costs_changes_no_other_cost() {
    assert_eq!(paid(&PRINTED, Zone::graveyard(YOU), false, false), 4);
    assert_eq!(paid(&PRINTED, Zone::graveyard(YOU), true, false), 2);
    assert_eq!(paid(&PLAIN, Zone::graveyard(YOU), false, true), 4);
    assert_eq!(paid(&PLAIN, Zone::graveyard(YOU), true, true), 2);
    assert_eq!(paid(&PRINTED, Zone::hand(YOU), true, false), 1);
    assert_eq!(paid(&PLAIN, Zone::hand(YOU), true, false), 4);
    assert_eq!(paid(&OTHER_WAY, Zone::graveyard(YOU), true, false), 4);
}

/// CR 601.2f: "this spell costs {3} less to cast this way" is so of the spell cast for its flashback cost alone, and adds to what a
/// permanent takes off.
#[test]
fn a_spell_costs_less_only_when_cast_by_its_flashback() {
    assert_eq!(paid(&CHEAPER_THIS_WAY, Zone::hand(YOU), true, false), 5);
    assert_eq!(paid(&CHEAPER_THIS_WAY, Zone::graveyard(YOU), false, false), 1);
    assert_eq!(paid(&CHEAPER_THIS_WAY, Zone::graveyard(YOU), true, false), 0);
}

/// Whether `n` mana limited by `restriction` casts `def` from `zone`: offered, and the mana is spent on it.
fn casts(def: &'static CardDef, zone: Zone, given: bool, restriction: ManaRestriction) -> bool {
    let mut g = game();
    let card = put(&mut g, def, zone);
    if given {
        give_flashback(&mut g, card);
    }
    float(&mut g, 4, Some(restriction));
    let Some(option) = offered(&mut g, card) else { return false };
    let r = next(&mut g);
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    loop {
        let r = next(&mut g);
        let RequestKind::PayCosts { options, .. } = &r.kind else { break };
        let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("the limited mana pays").clone();
        g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
    }
    assert_eq!(g.state.restricted_of(YOU).map(|(_, pool)| pool.total()).sum::<u32>(), 0, "the mana is spent");
    true
}

/// CR 106.6, 702.34a: "only to cast spells with flashback from a graveyard" asks that the card has flashback there, printed or
/// given; "only to cast spells from your graveyard" only where it is cast from.
#[test]
fn mana_for_flashback_and_for_your_graveyard_pays_for_what_is_cast_from_there() {
    let (altar, creeper) = (ManaRestriction::FlashbackSpellsFromGraveyards, ManaRestriction::SPELLS_FROM_YOUR_GRAVEYARD);
    for restriction in [altar, creeper] {
        assert!(casts(&PRINTED, Zone::graveyard(YOU), false, restriction));
        assert!(casts(&PLAIN, Zone::graveyard(YOU), true, restriction));
        assert!(!casts(&PRINTED, Zone::hand(YOU), false, restriction));
    }
    assert!(!casts(&OTHER_WAY, Zone::graveyard(YOU), false, altar));
    assert!(casts(&OTHER_WAY, Zone::graveyard(YOU), false, creeper));
}

/// CR 702.34a, 604.3: a card whose flashback its own text makes conditional has it only while the condition holds.
#[test]
fn a_card_has_flashback_only_while_its_own_condition_holds() {
    let mut g = game();
    let (has, hasnt) = (put(&mut g, &PRINTED, Zone::graveyard(YOU)), put(&mut g, &CONDITIONAL, Zone::graveyard(YOU)));
    assert!(has_flashback(&g, has) && !has_flashback(&g, hasnt));
    // An effect that gives it flashback gives it whatever its own text says.
    give_flashback(&mut g, hasnt);
    assert!(has_flashback(&g, hasnt));
}
