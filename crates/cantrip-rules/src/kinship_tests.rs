//! Kinship's look and reveal (`cantrip_mechanics::kinship::revealed`, CR 207.2c, 701.20): whoever looks is asked about the reveal
//! whatever the card is (CR 400.2), and only a card sharing a creature type with the creature is revealed. Test-only cards: an Elf
//! whose ability is the kinship wording ending in "put a +1/+1 counter on this creature", another Elf, a Goblin and a spell.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn kin(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = cantrip_mechanics::kinship::revealed(g, item)? {
        let n = g.mana_value(card) as i32;
        g.add_counters(item.object, CounterKind::PlusOne, n);
    }
    Ok(())
}

static ELDER: CardDef = CardDef {
    name: "Kinship Test Elder",
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Elf, Subtype::Shaman]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[ability(Cost::NONE, kin, "You may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, put a +1/+1 counter on this creature for each point of that card's mana value.")],
    ..CardDef::BLANK
};
static ELF: CardDef = CardDef { name: "Kinship Test Elf", types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(&[Subtype::Elf, Subtype::Warrior]), power: Some(1), toughness: Some(1), cost: mana("{3}"), ..CardDef::BLANK };
static GOBLIN: CardDef = CardDef { name: "Kinship Test Goblin", types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(&[Subtype::Goblin]), power: Some(1), toughness: Some(1), cost: mana("{3}"), ..CardDef::BLANK };
static SPELL: CardDef = CardDef { name: "Kinship Test Spell", types: TypeSet::of(&[CardType::Sorcery]), cost: mana("{3}"), ..CardDef::BLANK };

/// Resolves the Elder's ability with `library` as your library, giving `answers` to the questions asked: how many were asked, how
/// many cards were revealed, and the Elder's counters.
fn play(library: &[&'static CardDef], answers: &[Answer]) -> (usize, usize, i32) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&ELDER, &ELF, &GOBLIN, &SPELL])));
    let spell = table.id_of(&SPELL);
    let mut g = Game::new(table, &Setup { decks: vec![vec![spell; 20], vec![spell; 20]], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_player(YOU, |p| p.turn_began = 1);
    while let Some(&card) = g.state.zone(Zone::library(YOU)).first() {
        g.state.zone_remove(Zone::library(YOU), card);
    }
    for def in library.iter().rev() {
        let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::library(YOU)));
        g.state.zone_insert(Zone::library(YOU), 0, id);
    }
    let mut obj = Obj::new(g.cards.id_of(&ELDER), YOU, Zone::BATTLEFIELD);
    obj.timestamp = g.state.timestamp();
    let elder = g.state.push_obj(obj);
    g.state.zone_push(Zone::BATTLEFIELD, elder);

    let start = g.log.len();
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(elder)).expect("the ability is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    let mut asked = 0;
    for _ in 0..20 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::May { .. } => {
                asked += 1;
                answers[asked - 1].clone()
            }
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).unwrap();
    }
    let revealed = g.log[start..].iter().filter(|r| matches!(r.event, Event::Revealed { .. })).count();
    assert_eq!(g.state.zone(Zone::library(YOU)).len(), library.len(), "the card stays in the library");
    (asked, revealed, g.state.obj(elder).counters(CounterKind::PlusOne))
}

#[test]
fn a_card_sharing_one_creature_type_may_be_revealed() {
    assert_eq!(play(&[&ELF, &SPELL], &[Answer::Yes, Answer::Yes]), (2, 1, 3));
    assert_eq!(play(&[&ELF, &SPELL], &[Answer::Yes, Answer::No]), (2, 0, 0));
}

#[test]
fn a_card_sharing_no_creature_type_is_asked_about_and_never_revealed() {
    assert_eq!(play(&[&GOBLIN, &ELF], &[Answer::Yes, Answer::Yes]), (2, 0, 0));
    assert_eq!(play(&[&SPELL, &ELF], &[Answer::Yes, Answer::Yes]), (2, 0, 0));
}

#[test]
fn the_look_may_be_declined_and_an_empty_library_asks_nothing() {
    assert_eq!(play(&[&ELF], &[Answer::No]), (1, 0, 0));
    assert_eq!(play(&[], &[]), (0, 0, 0));
}
