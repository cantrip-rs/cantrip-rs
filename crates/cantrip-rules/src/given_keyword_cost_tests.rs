//! A keyword with an alternative cost equal to the mana cost, given to spells by a permanent (`SpellAlternative` with `ItsManaCost`,
//! `gains` and `end_step_rider`; Henzie "Toolbox" Torre's blitz, CR 702.152a), over test cards: what is paid, that it is a cost of
//! that keyword (`Query::casting_for`), which X keeps it, and what the permanent is left with once the giver is gone.

use crate::{Game, Setup, layers};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static FILLER: CardDef = CardDef { name: "Given Blitz Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// "It has haste and [the third of the card's delayed abilities]", the card the one this ability is printed on.
fn haste_and_an_ability(view: &dyn LayerQuery, source: ObjectId, c: &mut Chars) {
    c.keywords = c.keywords.with(Keyword::Haste);
    let slot = c.abilities.iter().position(|a| a.is_none()).expect("a free slot");
    c.abilities[slot] = Some(AbilityRef::delayed(view.text_of(source), 2));
}

/// "Each creature spell you cast with mana value 4 or greater has blitz. The blitz cost is equal to its mana cost."
static GIVER: CardDef = CardDef {
    name: "Given Blitz Test Giver",
    types: TypeSet::of(&[CardType::Artifact]),
    spell_alternatives: &[SpellAlternative {
        text: "Blitz",
        applies: |q, asker, spell, player| player == asker.controller && q.chars(spell).is(CardType::Creature) && q.mana_value(spell) >= 4,
        cost: InsteadOfManaCost::ItsManaCost(Cost::NONE),
        kind: WayKind::Blitz,
        gains: Some(1),
        end_step_rider: Some(0),
        ..SpellAlternative::PLAIN
    }],
    abilities: &[ability(SACRIFICE_THIS, nothing, "Sacrifice this artifact: Nothing.")],
    delayed: &[
        delayed_trigger(nothing, "Sacrifice it."),
        AbilityDef::Static(static_ability(Layer::Ability, |_, source, affected, _| affected == source, haste_and_an_ability, "It has haste and \"{0}: Nothing.\"")),
        ability(Cost::NONE, nothing, "{0}: Nothing."),
    ],
    ..CardDef::BLANK
};

/// "Blitz costs you pay cost {1} less."
static CHEAPER: CardDef = CardDef {
    name: "Given Blitz Test Cheaper",
    types: TypeSet::of(&[CardType::Artifact]),
    cost_changes: &[|q, _, _, costed, _| match costed {
        Costed::Spell(spell) if q.casting_for(spell, WayKind::Blitz) => CostDelta::less_of_keyword(1),
        _ => CostDelta::NONE,
    }],
    ..CardDef::BLANK
};

/// "Blitz costs you pay cost {4} less", "creature spells cost {1} more to cast" and "creature spells cost {1} less to cast".
static MUCH_CHEAPER: CardDef = CardDef {
    name: "Given Blitz Test Much Cheaper",
    cost_changes: &[|q, _, _, costed, _| match costed {
        Costed::Spell(spell) if q.casting_for(spell, WayKind::Blitz) => CostDelta::less_of_keyword(4),
        _ => CostDelta::NONE,
    }],
    ..CHEAPER
};
static TAX: CardDef = CardDef { name: "Given Blitz Test Tax", cost_changes: &[|_, _, _, _, _| CostDelta::more(1)], ..CHEAPER };
static DISCOUNT: CardDef = CardDef { name: "Given Blitz Test Discount", cost_changes: &[|_, _, _, _, _| CostDelta::less(1)], ..CHEAPER };

const fn creature(name: &'static str, cost: ManaCost) -> CardDef {
    CardDef { name, cost, types: TypeSet::of(&[CardType::Creature]), power: Some(3), toughness: Some(3), ..CardDef::BLANK }
}
static FIVE: CardDef = creature("Given Blitz Test Five", mana("{5}"));
static THREE: CardDef = creature("Given Blitz Test Three", mana("{3}"));
static VARIABLE: CardDef = creature("Given Blitz Test Variable", mana("{X}{2}"));
static COLORLESS: CardDef = creature("Given Blitz Test Colorless", mana("{C}{C}{C}{C}"));
static ONE_GENERIC: CardDef = creature("Given Blitz Test One Generic", mana("{1}{C}{C}{C}"));
static TWOBRID: CardDef = creature("Given Blitz Test Twobrid", mana("{2/R}{2/R}"));
/// A creature with no mana cost, and one that isn't a creature.
static NO_COST: CardDef = CardDef { has_cost: false, ..creature("Given Emerge Test No Cost", ManaCost::ZERO) };
static NO_CREATURE: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), ..creature("Given Emerge Test No Creature", mana("{5}")) };
/// "Each creature spell you cast has emerge. The emerge cost is equal to its mana cost."
static EMERGER: CardDef = CardDef {
    name: "Given Emerge Test Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    spell_alternatives: &[cantrip_mechanics::emerge::granted(cantrip_mechanics::statics::creature_spells_you_cast, "Emerge")],
    ..CardDef::BLANK
};
/// Its own blitz, for {2}.
static OWN: CardDef = CardDef { ways: &[WayDef { kind: WayKind::Blitz, ..way(cost("{2}"), ZoneKind::Hand, "Blitz {2}") }], ..creature("Given Blitz Test Own", mana("{4}")) };

fn put(g: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}

/// Your main phase with `card` in your hand, the giver and what makes blitz cheaper on the battlefield, and ten mana.
fn game(card: &'static CardDef) -> (Game, ObjectId, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &GIVER, &CHEAPER, &FIVE, &THREE, &VARIABLE, &OWN, &MUCH_CHEAPER, &TAX, &DISCOUNT, &COLORLESS, &ONE_GENERIC, &TWOBRID, &NO_COST, &NO_CREATURE, &EMERGER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    let card = put(&mut g, card, Zone::hand(YOU));
    let giver = put(&mut g, &GIVER, Zone::BATTLEFIELD);
    put(&mut g, &CHEAPER, Zone::BATTLEFIELD);
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.add_mana(YOU, Mana::C, 10, giver, None, ManaLasts::Step, false);
    (g, card, giver)
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// The ways the card in hand is offered, and the cast begun by the one `by` picks.
fn begin(g: &mut Game, card: ObjectId, by: fn(&ActionOption) -> bool) -> bool {
    let r = next(g);
    let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
    let Some(option) = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card) && by(o)) else { return false };
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).expect("a legal answer");
    true
}

/// Pays the cast begun, with an X of `x` where it asks for one, and gives the spell and the mana it took; none where the cast was
/// taken back.
fn pay(g: &mut Game, x: u32) -> Option<(ObjectId, u32)> {
    loop {
        let r = next(g);
        match &r.kind {
            RequestKind::PayCosts { announcing: true, .. } => g.answer(r.id, r.player, Answer::Announce(x)).expect("a legal X"),
            RequestKind::PayCosts { options, .. } => {
                let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("the pool pays");
                g.answer(r.id, r.player, Answer::Act(Action::of(pay))).expect("a legal answer")
            }
            // Each {2/R} as {2}.
            RequestKind::ChooseModes { eligible, .. } => g.answer(r.id, r.player, Answer::Modes(eligible.clone())).expect("a legal announcement"),
            _ => break,
        }
    }
    let spell = g.state.stack.last()?.object;
    Some((spell, 10 - g.state.player(YOU).pool.total()))
}

fn given(o: &ActionOption) -> bool {
    o.paid_by.is_some()
}
fn its_mana_cost(o: &ActionOption) -> bool {
    o.paid_by.is_none() && o.index == 0
}
fn its_own(o: &ActionOption) -> bool {
    o.paid_by.is_none() && o.index == 1
}

#[test]
fn the_cost_is_the_mana_cost_paid_as_a_cost_of_that_keyword() {
    let paid = |card, by| {
        let (mut g, card, _) = game(card);
        begin(&mut g, card, by).then(|| pay(&mut g, 0).expect("cast").1)
    };
    assert_eq!(paid(&FIVE, given), Some(4), "its mana cost, less what blitz costs are less");
    assert_eq!(paid(&FIVE, its_mana_cost), Some(5), "the mana cost itself is no blitz cost");
    assert_eq!(paid(&THREE, given), None, "a mana value of 3");
    assert_eq!(paid(&OWN, given), Some(3));
    assert_eq!(paid(&OWN, its_own), Some(1), "its own blitz cost is one too");
}

/// The owner's ruling, 2026-12-29: "blitz costs you pay cost {4} less" takes generic mana off the blitz cost, its X's and that of a
/// {2/R} announced as {2} included, and never off what else is in the total (CR 601.2f, 118.7a); "spells cost {1} less" takes it
/// off the whole total.
#[test]
fn a_change_of_the_keywords_cost_takes_nothing_off_the_rest_of_the_total() {
    let paid = |def: &'static CardDef, x: u32, changers: &[&'static CardDef]| {
        let set_up = || {
            let (mut g, card, _) = game(def);
            let cheaper = g.state.zone(Zone::BATTLEFIELD).iter().copied().find(|&id| std::ptr::eq(g.cards.get(g.state.obj(id).card), &CHEAPER)).expect("put there");
            g.state.zone_remove(Zone::BATTLEFIELD, cheaper);
            for &changer in changers {
                put(&mut g, changer, Zone::BATTLEFIELD);
            }
            (g, card)
        };
        let (mut g, card) = set_up();
        assert!(begin(&mut g, card, given));
        pay(&mut g, x).expect("cast").1
    };
    assert_eq!(paid(&COLORLESS, 0, &[&MUCH_CHEAPER, &TAX]), 5, "no generic mana in the blitz cost, and the tax whole");
    assert_eq!(paid(&COLORLESS, 0, &[&MUCH_CHEAPER, &TAX, &DISCOUNT]), 4, "the spell's own reduction takes the tax");
    assert_eq!(paid(&ONE_GENERIC, 0, &[&MUCH_CHEAPER, &MUCH_CHEAPER, &TAX]), 4, "two of them take the one generic mana once");
    assert_eq!(paid(&FIVE, 0, &[&MUCH_CHEAPER, &TAX]), 2, "generic mana enough");
    assert_eq!(paid(&VARIABLE, 2, &[&MUCH_CHEAPER, &TAX]), 1, "X's too");
    assert_eq!(paid(&TWOBRID, 0, &[&MUCH_CHEAPER, &TAX]), 1, "a monocolored hybrid announced as generic mana");
    assert_eq!(paid(&FIVE, 0, &[&TAX]), 6);
}

/// CR 202.3e, 601.4: the X announced may be what gives the spell the quality; one that doesn't takes the cast back.
#[test]
fn the_x_announced_has_to_keep_the_cost() {
    let paid = |x, by| {
        let (mut g, card, _) = game(&VARIABLE);
        assert!(begin(&mut g, card, by), "offered before X is known");
        pay(&mut g, x).map(|(_, paid)| paid)
    };
    assert_eq!(paid(2, given), Some(3));
    assert_eq!(paid(1, given), None);
    assert_eq!(paid(1, its_mana_cost), Some(3));
}

/// Resolves `spell`, `giver` sacrificed in response where it is given.
fn resolve_without(g: &mut Game, spell: ObjectId, giver: Option<ObjectId>) {
    if let Some(giver) = giver {
        let r = next(g);
        let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
        let sacrifice = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(giver)).expect("offered");
        g.answer(r.id, r.player, Answer::Act(Action::of(sacrifice))).expect("a legal answer");
    }
    while g.state.obj(spell).became.is_none() {
        let r = next(g);
        let answer = match &r.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::PayCosts { options, .. } => Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("a confirmation"))),
            other => panic!("{other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
        g.run();
    }
}

/// CR 611.3b, 611.3d, 608.3g: what the spell gained stays with the permanent; the static ability that would have it sacrificed is one
/// the spell has only while the giver gives it.
#[test]
fn the_giver_gone_leaves_what_was_gained_and_no_rider() {
    for (giver_leaves, riders) in [(false, 1), (true, 0)] {
        let (mut g, card, giver) = game(&FIVE);
        assert!(begin(&mut g, card, given));
        let (spell, _) = pay(&mut g, 0).expect("cast");
        resolve_without(&mut g, spell, giver_leaves.then_some(giver));
        assert_eq!(g.state.obj(giver).became.is_some(), giver_leaves);
        let permanent = g.state.obj(spell).became.expect("resolved");
        let chars = layers::chars(g.cards, &g.state, &g.log, permanent);
        assert!(chars.has(Keyword::Haste));
        assert!(chars.abilities.contains(&Some(AbilityRef::delayed(g.cards.id_of(&GIVER), 2))), "what the giver's text gives, not the permanent's");
        assert_eq!(g.state.delayed.len(), riders);
    }
}

/// CR 702.152b: the keyword two permanents give is two instances of it, and each speaks only of the cost paid for it. Its caster
/// chooses which to use, and the permanent is sacrificed where the one used is still given.
#[test]
fn the_keyword_of_each_of_two_givers_is_one_to_choose() {
    for (used, riders) in [(0, 0), (1, 1)] {
        let (mut g, card, first) = game(&FIVE);
        put(&mut g, &GIVER, Zone::BATTLEFIELD);
        let r = next(&mut g);
        let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
        let blitz: Vec<_> = options.iter().filter(|o| o.source == Some(card) && given(o)).collect();
        assert_eq!(blitz.len(), 2);
        g.answer(r.id, r.player, Answer::Act(Action::of(blitz[used]))).expect("a legal answer");
        let (spell, _) = pay(&mut g, 0).expect("cast");
        resolve_without(&mut g, spell, Some(first));
        assert_eq!(g.state.delayed.len(), riders);
    }
}

/// Emerge given for the mana cost (CR 702.119a, 118.6): a cost of that keyword, with the creature sacrificed as part of it, so none is
/// paid with nothing to sacrifice; no card without a mana cost is cast for it, and none that is no creature spell.
#[test]
fn emerge_given_for_the_mana_cost_is_for_creature_spells_that_have_one() {
    let emerges = |def| {
        let (mut g, card, _) = game(def);
        let emerger = put(&mut g, &EMERGER, Zone::BATTLEFIELD);
        put(&mut g, &THREE, Zone::BATTLEFIELD);
        let r = next(&mut g);
        let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
        options.iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(card) && o.paid_by.is_some_and(|by| by.object == emerger))
    };
    assert!(emerges(&THREE) && emerges(&VARIABLE));
    assert!(!emerges(&NO_COST));
    assert!(!emerges(&NO_CREATURE));
    let cost = EMERGER.spell_alternatives[0].cost.cost_for(mana("{X}{4}{R}"));
    assert_eq!((cost.mana, cost.parts.iter().count()), (mana("{X}{4}{R}"), 1));
}
