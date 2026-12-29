//! What a spell or ability is where mana is limited to kicked spells or to power-up abilities (CR 106.6: Elfhame Druid, Volshe Tideturner,
//! Quinjet Technician), over test cards: only a printed kicker kicks a spell (CR 702.33d), and only a power-up ability is one.

use crate::advice::{most_affordable_x, Advice};
use crate::pay::mana::activation_payment;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{CostSymbols, Frame, FrameKind, ManaPayment};

const YOU: PlayerId = PlayerId(0);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static FILLER: CardDef = CardDef { name: "Kicked Mana Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

const fn option(cost: ManaCost) -> Option<Kicker> {
    Some(Kicker { cost, extra: None, multi: false, waterbend: false })
}

/// A sorcery for {1} with "Kicker {2}".
static KICKER: CardDef = CardDef {
    name: "Kicked Mana Test Kicker",
    cost: mana("{1}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    text: "Kicker {2} (You may pay an additional {2} as you cast this spell.)\nNothing happens.",
    spell: spell(&[], nothing),
    kicker: option(mana("{2}")),
    ..CardDef::BLANK
};

/// The same with "Buyback {2}", whose cost the engine holds as it does a kicker's.
static BUYBACK: CardDef = CardDef { name: "Kicked Mana Test Buyback", text: "Buyback {2}\nNothing happens.", ..KICKER };

/// The same with "Kicker {X}": the kick is announced, then its X, 0 too.
static KICKER_X: CardDef = CardDef {
    name: "Kicked Mana Test Kicker X",
    text: "Kicker {X}\nNothing happens.",
    kicker: option(ManaCost { x: 1, ..ManaCost::ZERO }),
    ..KICKER
};

/// The same with "X can't be 0", so the X announced is the kick (CR 107.3a), and 0 is none (Thieving Skydiver).
static KICKED_BY_X: CardDef = CardDef { name: "Kicked Mana Test Kicked By X", text: "Kicker {X}. X can't be 0.\nNothing happens.", x_cant_be_zero: true, ..KICKER_X };

/// A creature with a power-up ability and another one for the same cost.
static POWERED: CardDef = CardDef {
    name: "Kicked Mana Test Powered",
    types: TypeSet::of(&[CardType::Creature]),
    abilities: &[ability(cost("{2}"), nothing, "Power-up \u{2014} {2}: Nothing.").power_up(), ability(cost("{2}"), nothing, "{2}: Nothing.")],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &KICKER, &BUYBACK, &KICKER_X, &KICKED_BY_X, &POWERED])));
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

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// Whether three mana only for kicked spells pays for `def`, cast with the numbers `announced` for its kicker and its X, and the most X
/// the advice said that mana pays for, where X was asked for.
fn kicked_mana_casts(def: &'static CardDef, announced: &[u32]) -> (bool, Option<u32>) {
    let mut g = game();
    let card = put(&mut g, def, Zone::hand(YOU));
    let source = g.state.zone(Zone::library(YOU))[0];
    g.state.add_mana(YOU, Mana::C, 3, source, Some(ManaRestriction::KickedSpells), ManaLasts::Step, false);
    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("priority") };
    let cast = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).expect("the cast is offered").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&cast))).expect("a legal answer");
    let mut announced = announced.iter().copied();
    let mut affordable = None;
    loop {
        let r = next(&mut g);
        let answer = match &r.kind {
            RequestKind::PayCosts { announcing: true, source, x_cost, least, most, .. } => {
                if let Some(x_cost) = x_cost.as_deref() {
                    affordable = most_affordable_x(&Advice::new(&g), YOU, *source, x_cost, *least, *most);
                }
                Answer::Announce(announced.next().expect("no more is asked for than the test says"))
            }
            RequestKind::PayCosts { options, .. } => match options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)) {
                Some(pay) => Answer::Act(Action::of(pay)),
                None => {
                    assert_eq!(announced.next(), None, "every number is asked for");
                    return (false, affordable);
                }
            },
            RequestKind::Priority { .. } => {
                assert_eq!(announced.next(), None, "every number is asked for");
                let on_stack = g.state.stack.last().is_some_and(|s| g.state.obj(s.object).card == g.cards.id_of(def));
                return (on_stack && g.state.restricted_of(YOU).map(|(_, pool)| pool.total()).sum::<u32>() < 3, affordable);
            }
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
}

/// CR 702.33d, 106.6: paying a printed kicker kicks the spell, one with {X} at 0 included; not paying it doesn't, and neither does paying a
/// buyback cost. The advice of how much X could be paid says so too.
#[test]
fn mana_for_kicked_spells_pays_only_with_a_kicker_paid() {
    assert_eq!(kicked_mana_casts(&KICKER, &[1]), (true, None));
    assert_eq!(kicked_mana_casts(&KICKER, &[0]), (false, None));
    assert_eq!(kicked_mana_casts(&KICKER_X, &[1, 2]), (true, Some(2)));
    assert_eq!(kicked_mana_casts(&KICKER_X, &[1, 0]), (true, Some(2)));
    assert_eq!(kicked_mana_casts(&KICKER_X, &[0]), (false, None));
    assert_eq!(kicked_mana_casts(&KICKED_BY_X, &[2]), (true, Some(2)));
    assert!(!kicked_mana_casts(&KICKED_BY_X, &[0]).0);
    assert_eq!(kicked_mana_casts(&BUYBACK, &[1]), (false, None));
}

/// Mana only for power-up abilities pays for one, and not for another ability of the same permanent.
#[test]
fn mana_for_power_up_abilities_pays_for_no_other_ability() {
    let mut g = game();
    let id = put(&mut g, &POWERED, Zone::BATTLEFIELD);
    let cx = Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let chars = cx.chars(id);
    let paid = |i: usize| -> ManaPayment {
        let AbilityDef::Activated(def) = &POWERED.abilities[i] else { panic!("an activated ability") };
        activation_payment(&cx, id, &chars, def, CostSymbols::NONE)
    };
    assert!(ManaRestriction::PowerUpAbilities.may_pay(&paid(0)));
    assert!(!ManaRestriction::PowerUpAbilities.may_pay(&paid(1)));
}
