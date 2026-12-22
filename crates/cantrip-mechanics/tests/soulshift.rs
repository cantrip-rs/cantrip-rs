//! Soulshift (CR 702.46) in the forms no printed card of the engine has yet, over test cards: with a number counted as the
//! permanent dies, granted by another permanent, and on a Spirit cheap enough to return itself. The printed form is in the
//! scenarios of its cards.

use cantrip_api::*;
use cantrip_mechanics::{soulshift, statics, triggers};
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

const fn spirit_card(name: &'static str, generic: u32) -> CardDef {
    CardDef {
        name,
        cost: ManaCost { generic, ..ManaCost::ZERO },
        types: TypeSet::of(&[CardType::Creature]),
        subtypes: SubtypeSet::of(&[Subtype::Spirit]),
        power: Some(1),
        toughness: Some(1),
        ..CardDef::BLANK
    }
}
static SPIRIT_2: CardDef = spirit_card("Soulshift Test Spirit of 2", 2);
static SPIRIT_3: CardDef = spirit_card("Soulshift Test Spirit of 3", 3);
static NO_SPIRIT: CardDef = CardDef { name: "Soulshift Test Beast", subtypes: SubtypeSet::of(&[Subtype::Beast]), ..spirit_card("", 1) };
static FILLER: CardDef = CardDef { name: "Soulshift Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// "X is the number of lands you control", as this dies.
fn dies_counting_lands(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let you = q.obj(source).controller;
    let lands = q.state().battlefield().iter().filter(|&&id| q.obj(id).controller == you && q.chars(id).is(CardType::Land)).count();
    triggers::this_dies(q, source, event).map(|fired| Fired { data: [lands as u32, 0], ..fired })
}

/// Its toughness is 0, as that of the next two is: it dies as soon as state-based actions are checked. At {9} it never returns itself.
static COUNTS: CardDef = CardDef {
    name: "Soulshift Test Counter",
    toughness: Some(0),
    abilities: &[soulshift::counted(when(EventMask::ZONE_CHANGE, dies_counting_lands), "Soulshift X, where X is the number of lands you control.")],
    ..spirit_card("", 9)
};
/// This one costs {2}, and has soulshift 2.
static CHEAP: CardDef = CardDef { name: "Soulshift Test Cheap", toughness: Some(0), abilities: &[soulshift::trigger::<2>("Soulshift 2")], ..spirit_card("", 2) };
static PLAIN: CardDef = CardDef { name: "Soulshift Test Plain", toughness: Some(0), ..spirit_card("", 9) };

fn creatures(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature)
}
static GIVER: CardDef = CardDef {
    name: "Soulshift Test Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    delayed: &[soulshift::trigger::<2>("Soulshift 2")],
    statics: &[static_ability(Layer::Ability, creatures, statics::grant_delayed_ability, "Creatures have soulshift 2.")],
    ..CardDef::BLANK
};

/// `permanents` on the battlefield, and one of each test card in the graveyard: the cards soulshift asks to choose from, by name
/// (none where at most one can be chosen: that one is, unasked), and those in the hand once the first is chosen and returned.
fn shifted(permanents: &[&'static CardDef]) -> (Vec<&'static str>, Vec<&'static str>) {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &SPIRIT_2, &SPIRIT_3, &NO_SPIRIT, &COUNTS, &CHEAP, &PLAIN, &GIVER])));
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
    let mut put = |def, zone| {
        let id = g.state.push_obj(Obj::new(cards.id_of(def), YOU, zone));
        g.state.zone_push(zone, id);
    };
    for card in [&SPIRIT_2, &SPIRIT_3, &NO_SPIRIT] {
        put(card, Zone::graveyard(YOU));
    }
    for card in permanents {
        put(card, Zone::BATTLEFIELD);
    }
    g.state.see_statics();
    let mut offered = Vec::new();
    for _ in 0..20 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let reply = match &r.kind {
            RequestKind::ChooseTarget { candidates, .. } => {
                offered = candidates.iter().map(|t| match t {
                    Target::Object(id) => cards.get(g.state.obj(*id).card).name,
                    other => panic!("not a card: {other:?}"),
                }).collect();
                Answer::Targets(candidates[..1].to_vec())
            }
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::May { .. } => Answer::Yes,
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(r.id, r.player, reply).expect("a legal answer");
    }
    let hand = g.state.zone(Zone::hand(YOU)).iter().map(|&id| cards.get(g.state.obj(id).card).name).filter(|&name| name != FILLER.name).collect();
    offered.sort_unstable();
    (offered, hand)
}

/// X is counted as it dies, and judged again with the same X as the ability resolves.
#[test]
fn a_counted_number_is_the_one_its_trigger_counted() {
    assert_eq!(shifted(&[&COUNTS, &FILLER]), (vec![], vec![]), "X is 1: no Spirit card is that cheap");
    assert_eq!(shifted(&[&COUNTS, &FILLER, &FILLER]), (vec![], vec![SPIRIT_2.name]), "X is 2");
    assert_eq!(shifted(&[&COUNTS, &FILLER, &FILLER, &FILLER]).0, [SPIRIT_2.name, SPIRIT_3.name], "X is 3");
}

/// The target is chosen once the creature is in the graveyard, so a Spirit card that is cheap enough may be its own.
#[test]
fn a_spirit_may_return_itself() {
    assert_eq!(shifted(&[&CHEAP]).0, [CHEAP.name, SPIRIT_2.name]);
}

/// A creature that has soulshift from another permanent as it dies returns a card (CR 603.10a).
#[test]
fn soulshift_can_be_granted() {
    assert_eq!(shifted(&[&PLAIN]), (vec![], vec![]), "it has none of its own");
    assert_eq!(shifted(&[&GIVER, &PLAIN]), (vec![], vec![SPIRIT_2.name]));
}
