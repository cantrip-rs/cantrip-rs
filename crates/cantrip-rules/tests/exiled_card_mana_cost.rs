//! "Exile a creature card from your graveyard and pay its mana cost" as an activation cost (`PayRule::more_mana`), played on a table
//! of test-only cards: the mana cost of the card chosen as the cost is announced is part of the total (CR 601.2b, 601.2f by way of
//! 602.2b), against pools of exactly that mana and of one less, and the naive guess of what looks payable (`looks_payable`) says
//! the same as the payment does.

use std::sync::OnceLock;

use cantrip_api::pay::{chosen, PayParts, PayRule};
use cantrip_api::*;
use cantrip_rules::{looks_payable, Advice, Game, Setup};
use cantrip_state::{Frame, FrameKind};

static EXILE_AND_PAY: PayRule = PayRule {
    more_mana: Some(|q, _, exiled| exiled.iter().fold(ManaCost::ZERO, |sum, &id| sum.plus(&q.mana_cost(id)))),
    ..chosen::EXILE_FROM_GRAVEYARD
};

fn creature_card_with_a_mana_cost(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.card(q.chars(id).card).has_cost
}

fn draw_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    Ok(())
}

/// The ability's own {1} beside the card's mana cost.
static PROBE: CardDef = CardDef {
    name: "Brink Probe",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(
        Cost { mana: mana("{1}"), parts: PayParts::one_filtered(&EXILE_AND_PAY, 1, creature_card_with_a_mana_cost), ..Cost::NONE },
        draw_one,
        "{1}, Exile a creature card from your graveyard and pay its mana cost: Draw a card.",
    )],
    ..CardDef::BLANK
};

/// "Activated abilities cost {1} more", and {1} less: what changes the total meets the card's mana as the rest of it.
static TAX: CardDef = CardDef { name: "Brink Tax", abilities: &[], cost_changes: &[one_more], ..PROBE };
static RELIEF: CardDef = CardDef { name: "Brink Relief", abilities: &[], cost_changes: &[one_less], ..PROBE };

fn one_more(_: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if matches!(costed, Costed::Ability(..)) { CostDelta::more(1) } else { CostDelta::NONE }
}

fn one_less(_: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if matches!(costed, Costed::Ability(..)) { CostDelta::less(1) } else { CostDelta::NONE }
}

const fn creature(name: &'static str, cost: &'static str) -> CardDef {
    CardDef { name, cost: mana(cost), types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), ..CardDef::BLANK }
}

static RED: CardDef = creature("Creature 1RR", "{1}{R}{R}");
static GREEN: CardDef = creature("Creature G", "{G}");
static WITH_X: CardDef = creature("Creature XG", "{X}{G}");
static FREE: CardDef = creature("Creature 0", "{0}");
static COSTLESS: CardDef = CardDef { has_cost: false, ..creature("Creature Costless", "") };
static ARTIFACT: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), power: None, toughness: None, ..creature("Artifact 0", "{0}") };
static SOURCE: CardDef = CardDef { name: "Brink Source", abilities: &[], ..PROBE };
static FILLER: CardDef = CardDef { name: "Brink Filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new([&PROBE, &TAX, &RELIEF, &RED, &GREEN, &WITH_X, &FREE, &COSTLESS, &ARTIFACT, &SOURCE, &FILLER]))
}

const YOU: PlayerId = PlayerId(0);

/// Your first main phase with the probe and `others` on the battlefield, `graveyard` in your graveyard, and the mana of `pool`,
/// a letter for each.
fn at(others: &[&'static CardDef], graveyard: &[&'static CardDef], pool: &str) -> Game {
    let table = table();
    let deck = vec![table.id_of(&FILLER); 20];
    let mut game = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    game.verify = true;
    while !game.state.agenda.is_empty() {
        game.state.frame_remove(0);
    }
    game.state.update_turn(|t| {
        t.number = 3;
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game.state.update_player(YOU, |p| p.turn_began = 3);
    game.state.frame_push(Frame::new(FrameKind::Priority));
    let mut put = |card: &'static CardDef, zone: Zone| {
        let id = game.state.push_obj(Obj::new(table.id_of(card), YOU, zone));
        game.state.zone_push(zone, id);
        id
    };
    put(&PROBE, Zone::BATTLEFIELD);
    for card in others {
        put(card, Zone::BATTLEFIELD);
    }
    for card in graveyard {
        put(card, Zone::graveyard(YOU));
    }
    let source = put(&SOURCE, Zone::BATTLEFIELD);
    for letter in pool.chars() {
        let mana = match letter {
            'R' => Mana::R,
            'G' => Mana::G,
            'C' => Mana::C,
            other => panic!("no mana {other}"),
        };
        game.state.add_mana(YOU, mana, 1, source, None, ManaLasts::Step, false);
    }
    game.state.see_statics();
    game.run();
    game
}

/// Activates the probe's ability, exiling `exiled`: whether that could be finished, and what the naive guess said of it.
fn activate(game: &mut Game, exiled: &'static CardDef) -> (bool, bool) {
    let request = game.pending().cloned().unwrap();
    let RequestKind::Priority { options } = &request.kind else { panic!("{request:?}") };
    let option = options.iter().find(|o| o.kind == ActionKind::ActivateAbility).expect("the activation is on offer").clone();
    let looks = looks_payable(&Advice::new(game), YOU, &option);
    game.answer(request.id, YOU, Answer::Act(Action::of(&option))).unwrap();
    for _ in 0..20 {
        game.run();
        let request = game.pending().cloned().unwrap();
        let answer = match &request.kind {
            RequestKind::ChooseCards { cards, .. } => {
                Answer::Cards(vec![*cards.iter().find(|&&id| game.name(id) == exiled.name).expect("it may be exiled")])
            }
            RequestKind::PayCosts { options, .. } => {
                let on = options
                    .iter()
                    .find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana))
                    .or_else(|| options.iter().find(|o| o.kind == ActionKind::CancelCasting));
                Answer::Act(Action::of(on.expect("a way on")))
            }
            RequestKind::Priority { .. } => return (!game.state.stack.is_empty(), looks),
            other => panic!("unexpected question {other:?}"),
        };
        game.answer(request.id, request.player, answer).unwrap();
    }
    panic!("the activation did not finish");
}

fn names(game: &Game, zone: Zone) -> Vec<&'static str> {
    game.state.zone(zone).iter().map(|&id| game.name(id)).collect()
}

/// Exiling `exiled` with `others` on the battlefield costs `owed`: that pool pays it and is emptied, and with any one of its mana
/// missing the activation is taken back, the card still in the graveyard (CR 734.1). The naive guess knows as much.
fn costs(others: &[&'static CardDef], exiled: &'static CardDef, owed: &str) {
    let mut game = at(others, &[exiled], owed);
    assert_eq!(activate(&mut game, exiled), (true, true), "{} for {owed}", exiled.name);
    assert_eq!(game.state.player(YOU).pool.total(), 0, "{owed} is all spent");
    assert_eq!((names(&game, Zone::graveyard(YOU)), names(&game, Zone::exile(YOU))), (vec![], vec![exiled.name]));
    for place in 0..owed.len() {
        let mut less = owed.to_string();
        less.remove(place);
        let mut game = at(others, &[exiled], &less);
        assert_eq!(activate(&mut game, exiled), (false, false), "{} for {less}", exiled.name);
        assert_eq!((names(&game, Zone::graveyard(YOU)), names(&game, Zone::exile(YOU))), (vec![exiled.name], vec![]));
    }
}

/// The card's mana cost is paid with the ability's own mana, each colored symbol with its color; an {X} of it is 0 (CR 107.3g).
#[test]
fn the_exiled_card_s_mana_cost_is_part_of_the_total() {
    costs(&[], &RED, "CCRR");
    costs(&[], &GREEN, "CG");
    costs(&[], &WITH_X, "CG");
    costs(&[], &FREE, "C");
}

/// What changes the cost of activated abilities changes that total once (CR 601.2f): a reduction reaches the card's generic mana.
#[test]
fn a_cost_change_meets_the_whole_total() {
    costs(&[&TAX], &RED, "CCCRR");
    costs(&[&RELIEF], &RED, "CRR");
    costs(&[&RELIEF, &RELIEF], &RED, "RR");
}

/// The card is the one chosen as the cost is announced: the pool pays the green one's cost, not the red one's.
#[test]
fn the_total_is_that_of_the_card_chosen() {
    let mut game = at(&[], &[&RED, &GREEN], "CG");
    assert_eq!(activate(&mut game, &GREEN), (true, true));
    assert_eq!(names(&game, Zone::exile(YOU)), vec![GREEN.name]);
    let mut game = at(&[], &[&RED, &GREEN], "CG");
    assert_eq!(activate(&mut game, &RED), (false, true), "it looks payable with the other card");
    assert_eq!(names(&game, Zone::graveyard(YOU)), vec![RED.name, GREEN.name]);
}

/// A creature card with no mana cost is no card whose mana cost could be paid (CR 118.6), nor is a card of another type taken: a
/// menu that offers the activation says it can't be paid.
#[test]
fn a_card_with_no_mana_cost_is_not_exiled_for_it() {
    let game = at(&[], &[&COSTLESS, &ARTIFACT], "CCCCC");
    let request = game.pending().cloned().unwrap();
    let RequestKind::Priority { options } = &request.kind else { panic!("{request:?}") };
    let offered = options.iter().find(|o| o.kind == ActionKind::ActivateAbility);
    assert!(offered.is_none_or(|o| !looks_payable(&Advice::new(&game), YOU, o)));
}
