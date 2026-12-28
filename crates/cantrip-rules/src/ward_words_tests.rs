//! Ward's costs other than mana and life (CR 702.21a, 118.12a) - collect evidence, a discard, discard or pay, poison counters,
//! the sacrifices - ask in words that say what declining does as the ward ability resolves: the spell, or the ability, is
//! countered; it can't be countered (CR 101.2), and declining counters nothing; or it has left the stack, and there is
//! nothing to counter. The payment is asked in every case, of the same verb; only its words differ. Over a test permanent
//! with each form, its ward trigger put on the stack about each kind of spell or ability and resolved.

use super::*;
use crate::Game as RulesGame;
use cantrip_mechanics::triggers;
use cantrip_state::{Frame, FrameKind};
use std::sync::OnceLock;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// Every ward form whose payment is not mana and life, in the order of `FORMS`.
static WARDED: CardDef = CardDef {
    name: "Ward Words Test Warded",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        triggers::ward_collect_evidence::<4>("Ward--Collect evidence 4."),
        triggers::ward_discard("Ward--Discard a card."),
        triggers::ward_discard_at_random("Ward--Discard a card at random."),
        triggers::ward_discard_or_pay::<2>("Ward--Discard a card or pay {2}."),
        triggers::ward_poison::<5>("Ward--Get five poison counters."),
        triggers::ward_sacrifice::<2>("Ward--Sacrifice two permanents."),
        triggers::ward_sacrifice::<3>("Ward--Sacrifice three permanents."),
        triggers::ward_sacrifice_nonland::<3>("Ward--Sacrifice three nonland permanents."),
        triggers::ward_sacrifice_a_food("Ward--Sacrifice a Food."),
        triggers::ward_sacrifice_a_creature("Ward--Sacrifice a creature."),
        triggers::ward_sacrifice_a_legendary_artifact_or_legendary_creature("Ward--Sacrifice a legendary artifact or legendary creature."),
        triggers::ward_sacrifice_a_permanent_with_mana_value_1_or_greater("Ward--Sacrifice a permanent with mana value 1 or greater."),
    ],
    ..CardDef::BLANK
};
static SPELL: CardDef = CardDef { name: "Ward Words Test Spell", types: TypeSet::of(&[CardType::Instant]), ..CardDef::BLANK };
/// "This spell can't be countered" (CR 101.2).
static PRINTED: CardDef = CardDef { name: "Ward Words Test Printed", types: TypeSet::of(&[CardType::Instant]), keywords: Keywords::of(&[Keyword::CantBeCountered]), ..CardDef::BLANK };
/// A legendary artifact creature Food with mana value 4: what each sacrifice takes, and evidence in a graveyard.
static RELIC: CardDef = CardDef {
    name: "Ward Words Test Relic",
    cost: mana("{4}"),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Food]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};
/// A nonlegendary artifact creature Food: more permanents, and a card in hand.
static TRINKET: CardDef = CardDef {
    name: "Ward Words Test Trinket",
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Food]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};
/// "Abilities you control can't be countered" (Spider-Punk's shape): every ability.
fn every_ability(_: &dyn Query, _: &Asker, _: &StackItem) -> bool {
    true
}
static SHIELD: CardDef = CardDef { name: "Ward Words Test Shield", types: TypeSet::of(&[CardType::Artifact]), uncounterable_abilities: &[every_ability], ..CardDef::BLANK };

fn cards() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new([&WARDED, &SPELL, &PRINTED, &RELIC, &TRINKET, &SHIELD]))
}

/// What the ward ability's "that spell or ability" is as it resolves.
#[derive(Clone, Copy, Debug)]
enum Subject {
    /// A spell on the stack that can be countered.
    Spell,
    /// A spell on the stack that can't be.
    Uncounterable,
    /// An ability on the stack that can be countered.
    Ability,
    /// An ability on the stack a static ability keeps from being countered.
    ShieldedAbility,
    /// A spell that has left the stack.
    GoneSpell,
    /// An ability that has left the stack.
    GoneAbility,
}

fn put(g: &mut RulesGame, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(cards().id_of(def), owner, zone));
    g.state.zone_push(zone, id);
    id
}

/// The question ward ability `ward` of `WARDED` asks THEM as it resolves about `subject`: THEM has a card in hand, one in the
/// graveyard with mana value 4, and three nonland permanents - a legendary one, each a creature and a Food - so every form is
/// asked.
fn asked(ward: u8, subject: Subject) -> (Question, Option<&'static Question>) {
    let mut g = RulesGame::new(cards(), &crate::Setup { decks: vec![vec![], vec![]], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    let warded = put(&mut g, &WARDED, YOU, Zone::BATTLEFIELD);
    put(&mut g, &RELIC, THEM, Zone::BATTLEFIELD);
    let trinket = put(&mut g, &TRINKET, THEM, Zone::BATTLEFIELD);
    put(&mut g, &TRINKET, THEM, Zone::BATTLEFIELD);
    put(&mut g, &TRINKET, THEM, Zone::hand(THEM));
    put(&mut g, &RELIC, THEM, Zone::graveyard(THEM));
    let spell_on_stack = |g: &mut RulesGame, def: &'static CardDef| {
        let id = put(g, def, THEM, Zone::STACK);
        g.state.stack_push(crate::actions::stack_item(StackKind::Spell, id, AbilityRef { card: cards().id_of(def), index: 0 }, THEM, &[]));
        id
    };
    let ability_on_stack = |g: &mut RulesGame| {
        g.state.stack_push(crate::actions::stack_item(StackKind::Activated, trinket, AbilityRef { card: cards().id_of(&TRINKET), index: 0 }, THEM, &[]));
        g.state.stack.last().unwrap().serial
    };
    let (about, by) = match subject {
        Subject::Spell => {
            let spell = spell_on_stack(&mut g, &SPELL);
            (Target::Object(spell), spell)
        }
        Subject::Uncounterable => {
            let spell = spell_on_stack(&mut g, &PRINTED);
            (Target::Object(spell), spell)
        }
        Subject::Ability => (Target::Ability(ability_on_stack(&mut g)), trinket),
        Subject::ShieldedAbility => {
            put(&mut g, &SHIELD, THEM, Zone::BATTLEFIELD);
            (Target::Ability(ability_on_stack(&mut g)), trinket)
        }
        Subject::GoneSpell => {
            let spell = put(&mut g, &SPELL, THEM, Zone::graveyard(THEM));
            (Target::Object(spell), spell)
        }
        Subject::GoneAbility => {
            let serial = ability_on_stack(&mut g);
            g.state.stack_remove(0);
            (Target::Ability(serial), trinket)
        }
    };
    let mut item = crate::actions::stack_item(StackKind::Triggered, warded, AbilityRef { card: cards().id_of(&WARDED), index: ward }, YOU, &[]);
    item.subject = about;
    item.data = [u32::from(THEM.0), by.0];
    g.state.stack_push(item);
    let serial = g.state.stack.last().unwrap().serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    g.run();
    let request = g.pending().expect("the ward's payment is asked");
    assert_eq!(request.player, THEM, "{ward} {subject:?}");
    match &request.kind {
        RequestKind::May { source, purpose: Purpose::Ask(question) } => {
            assert_eq!(*source, by, "asked on the spell or the ability's source");
            (**question, None)
        }
        RequestKind::UnlessPays { source, subject, question, payment, .. } => {
            assert_eq!((*source, *subject), (warded, by), "asked of the ward permanent, about the spell or the ability's source");
            (**question, Some(*payment))
        }
        other => panic!("{ward} {subject:?}: {other:?}"),
    }
}

/// A ward form: its index on `WARDED`, its verb, what paying does as its question begins, where the spell or the ability's
/// source is named, its declining button while declining counters, and whether it is a payment (`UnlessPays`), named after
/// the ward permanent, or a yes-or-no question on the spell or ability.
struct Form {
    ward: u8,
    verb: &'static str,
    pay: &'static str,
    countered_no: &'static str,
    payment: bool,
}

const FORMS: [Form; 12] = [
    Form { ward: 0, verb: "Countered", pay: "collect evidence", countered_no: "Let it be countered", payment: true },
    Form { ward: 1, verb: "DiscardUnlessCountered", pay: "Discard a card", countered_no: "Let it be countered", payment: false },
    Form { ward: 2, verb: "DiscardAtRandomUnlessCountered", pay: "Discard a card at random", countered_no: "Let it be countered", payment: false },
    Form { ward: 3, verb: "Countered", pay: "pay {cost}, or discard a card", countered_no: "Don't pay", payment: true },
    Form { ward: 4, verb: "PoisonUnlessCountered", pay: "Get five poison counters", countered_no: "Let it be countered", payment: false },
    Form { ward: 5, verb: "SacrificeUnlessCountered", pay: "Sacrifice two permanents", countered_no: "Let it be countered", payment: false },
    Form { ward: 6, verb: "SacrificeUnlessCountered", pay: "Sacrifice three permanents", countered_no: "Let it be countered", payment: false },
    Form { ward: 7, verb: "SacrificeNonlandUnlessCountered", pay: "Sacrifice three nonland permanents", countered_no: "Let it be countered", payment: false },
    Form { ward: 8, verb: "SacrificeFoodUnlessCountered", pay: "Sacrifice a Food", countered_no: "Let it be countered", payment: false },
    Form { ward: 9, verb: "SacrificeCreatureUnlessCountered", pay: "Sacrifice a creature", countered_no: "Let it be countered", payment: false },
    Form {
        ward: 10,
        verb: "SacrificeLegendaryUnlessCountered",
        pay: "Sacrifice a legendary artifact or legendary creature",
        countered_no: "Let it be countered",
        payment: false,
    },
    Form {
        ward: 11,
        verb: "SacrificeValuedUnlessCountered",
        pay: "Sacrifice a permanent with mana value 1 or greater",
        countered_no: "Let it be countered",
        payment: false,
    },
];

/// Each form asks, of a spell that can be countered, as it always did ("Discard a card, or {source} is countered?"), and of
/// an ability in its ability's words; of one that can't be countered, that it can't be, with "Don't pay"; of one that has
/// left the stack, that there is nothing to counter. The verb, and for a payment its own question, stay the same in every
/// case, so the bots and the speculation read it as before.
#[test]
fn each_ward_form_says_what_declining_does_as_it_is_asked() {
    for form in &FORMS {
        let (on, gone, ability_gone) = if form.payment {
            ("{subject}", "? There is nothing left to counter".to_owned(), "? There is nothing left to counter".to_owned())
        } else {
            ("{source}", "? {source} has left the stack".to_owned(), "? {source}'s ability has left the stack".to_owned())
        };
        let pay = form.pay;
        let countered = format!("{pay}, or {on} is countered?");
        // (what it is about, the question, its declining button, whether declining counters)
        let cases = [
            (Subject::Spell, countered.clone(), form.countered_no, true),
            (Subject::Ability, format!("{pay}, or {on}'s ability is countered?"), form.countered_no, true),
            (Subject::Uncounterable, format!("{pay}? {on} can't be countered"), "Don't pay", false),
            (Subject::ShieldedAbility, format!("{pay}? {on}'s ability can't be countered"), "Don't pay", false),
            (Subject::GoneSpell, format!("{pay}{gone}"), "Don't pay", false),
            (Subject::GoneAbility, format!("{pay}{ability_gone}"), "Don't pay", false),
        ];
        let mut first = None;
        for (subject, ask, no, counters) in cases {
            let (question, payment) = asked(form.ward, subject);
            assert_eq!((question.verb, question.ask, question.no), (form.verb, ask.as_str(), no), "{} {subject:?}", form.pay);
            assert_eq!(question.detail.contains("counters nothing"), !counters, "{} {subject:?}: {}", form.pay, question.detail);
            if let Some(payment) = payment {
                assert_eq!(payment.ask, countered, "the payment's own question stays the one it is");
                assert!(first.is_none_or(|p| std::ptr::eq(p, payment)), "one payment, whatever its words");
                first = Some(payment);
            }
            let same_default = if form.payment && form.ward == 3 { question.yes_is_default } else { !question.yes_is_default };
            assert!(same_default, "{} {subject:?}: the default answer is the one it was", form.pay);
        }
    }
}
