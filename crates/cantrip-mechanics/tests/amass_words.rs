//! Amass (CR 701.47a) makes its Army through the words of the amassing text (CR 612.4): an Army made where no text was
//! changed is its token as printed - no copiable values of its own (CR 111.4, 707.2) - and one made by a changed type word
//! is what the changed text says. Whatever text change comes later, and whatever copies it, reads the same (CR 612, 707.2).
use cantrip_api::*;
use cantrip_mechanics::{amass, tokens};
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind, Span, INLINE_TARGETS};

const YOU: PlayerId = PlayerId(0);

fn find(g: &dyn Game, def: &'static CardDef) -> Vec<ObjectId> {
    g.state().zone(Zone::BATTLEFIELD).iter().copied().filter(|&id| g.obj(id).card == g.card_id(def)).collect()
}

/// The one Army `amass` made, of the Orc Army token: amassing Orcs 1 from `source`.
fn amass_orcs(g: &mut dyn Game, source: ObjectId) -> ObjectId {
    let army = amass::amass_army(g, YOU, source, &tokens::ORC_ARMY, Subtype::Orc, 1).ok().flatten().expect("an Army");
    g.end_sentence();
    army
}

fn subtypes(g: &dyn Game, id: ObjectId) -> SubtypeSet {
    g.chars(id).subtypes
}

/// No text change anywhere: the Army is the printed Orc Army token, with no copy values, its words printed - and no text
/// change has been made in the game (`GameState::text_changed`), as a game with no text-changing effect never has one.
fn printed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let army = amass_orcs(g, item.object);
    assert_eq!(subtypes(g, army), SubtypeSet::of(&[Subtype::Orc, Subtype::Army]));
    assert_eq!((g.chars(army).power, g.chars(army).toughness), (Some(1), Some(1)));
    assert!(!g.state().text_changed, "no text change has been made");
    assert!(g.obj(army).copy.is_none(), "an Army made by printed text has no copy values: {:?}", g.obj(army).copy.map(|c| c.card));
    assert!(g.words(army).is_printed(), "its words are printed");
    assert_eq!(g.copiable_values(army), Copiable::of(g.card_id(&tokens::ORC_ARMY)), "its copiable values are its card's");
    Ok(())
}

/// A later text change on the Army, then a copy of it: the change applies (CR 612.1, 613.1c), and the copy is of the
/// Army's copiable values, which no text-changing effect is part of (CR 707.2): an Orc Army. Then the Army dies, and its
/// last known words are the ones it had (CR 608.2h).
fn later_change(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let army = amass_orcs(g, item.object);
    g.add_effect(item.object, army, EffectKind::ChangeText { from: Word::Subtype(Subtype::Orc), to: Word::Subtype(Subtype::Elf) }, Duration::Indefinite);
    g.end_sentence();
    assert_eq!(subtypes(g, army), SubtypeSet::of(&[Subtype::Elf, Subtype::Army]), "the change applies to the Army");
    assert_eq!(g.words(army).subtype(Subtype::Orc), Subtype::Elf);
    let copy = g.create_token_copies(army, YOU, 1)?;
    g.end_sentence();
    let [copy] = copy[..] else { panic!("one token copy") };
    assert_eq!(subtypes(g, copy), SubtypeSet::of(&[Subtype::Orc, Subtype::Army]), "the text change is not copied");
    g.destroy(army);
    g.end_sentence();
    assert_eq!(g.words(army).subtype(Subtype::Orc), Subtype::Elf, "last known words");
    assert!(g.words(copy).is_printed(), "a copy of a printed Army has printed words");
    Ok(())
}

/// The amassing text's "Orcs" changed to "Elves": the Army is an Elf Army, named for it, whose copiable values say so
/// (CR 612.4, 111.4, 707.2) - and a copy of it is one too. "Army" is amass's own word, which no change to the card's text
/// reaches (CR 701.47a).
fn changed_type(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let source = find(g, &RULE_SOURCE)[0];
    g.add_effect(source, source, EffectKind::ChangeText { from: Word::Subtype(Subtype::Orc), to: Word::Subtype(Subtype::Elf) }, Duration::Indefinite);
    g.end_sentence();
    g.add_effect(source, source, EffectKind::ChangeText { from: Word::Subtype(Subtype::Army), to: Word::Subtype(Subtype::Goblin) }, Duration::Indefinite);
    g.end_sentence();
    let army = amass_orcs(g, source);
    assert_eq!(subtypes(g, army), SubtypeSet::of(&[Subtype::Elf, Subtype::Army]));
    assert_eq!(g.chars(army).name, "Elf Army Token");
    assert!(!g.words(army).is_printed());
    let copy = g.create_token_copies(army, YOU, 1)?;
    g.end_sentence();
    let [copy] = copy[..] else { panic!("one token copy") };
    assert_eq!(subtypes(g, copy), SubtypeSet::of(&[Subtype::Elf, Subtype::Army]), "its copiable values are the changed text's");
    Ok(())
}

static PRINTED: CardDef = CardDef {
    name: "Amass words probe", types: TypeSet::of(&[CardType::Artifact]),
    delayed: &[delayed_trigger(printed, "Amass with printed words")], ..CardDef::BLANK
};
static LATER: CardDef = CardDef { name: "Amass later change probe", delayed: &[delayed_trigger(later_change, "Amass, then change")], ..PRINTED };
static CHANGED: CardDef = CardDef { name: "Amass changed text probe", delayed: &[delayed_trigger(changed_type, "Amass by changed text")], ..PRINTED };
static RULE_SOURCE: CardDef = CardDef { name: "Amass words rule source", delayed: &[], ..PRINTED };

fn run(probe: &'static CardDef) {
    let cards = Box::leak(Box::new(CardTable::new([probe, &RULE_SOURCE, &tokens::ORC_ARMY])));
    let mut game = RulesGame::new(cards, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    game.verify = true;
    let mut put = |def, zone| {
        let id = game.state.push_obj(Obj::new(cards.id_of(def), YOU, zone));
        game.state.zone_push(zone, id);
        id
    };
    let source = put(probe, Zone::BATTLEFIELD);
    put(&RULE_SOURCE, Zone::BATTLEFIELD);
    game.state.stack_push(StackItem { chosen: None, instance: AbilityAcquisition::OWN, event_amount: None,
        kind: StackKind::Triggered, object: source, ability: AbilityRef::delayed(cards.id_of(probe), 0), controller: YOU,
        inline_targets: [Target::None; INLINE_TARGETS], target_count: 0, inline_spec_of: [0; INLINE_TARGETS],
        x: 0, kicked: 0, counted: 0, paid: 0, modes: 0, way: 0, choice: 0,
        subject: Target::None, data: [0, 0], members: Span::default(), serial: 0,
        gift: None, shares: StackItem::NO_SHARES, slot_players: StackItem::NO_SHARES, opponent_choosing: None, target_check: Default::default(), spill: 0, exile_instead: ExileInsteads::NONE,
        flashback: false, attacking: false, since: 0, tapped_since: 0, copied: false, cast_known: u32::MAX,
        acquired: Acquired::OWN, words: Words::NONE,
    });
    let serial = game.state.stack.last().unwrap().serial;
    game.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    game.run();
    assert!(game.state.stack.is_empty(), "the probe resolved");
}

#[test]
fn an_army_made_where_no_text_changed_is_its_printed_token() {
    run(&PRINTED);
}

#[test]
fn a_later_text_change_applies_to_the_army_and_is_not_copied() {
    run(&LATER);
}

#[test]
fn an_army_made_by_a_changed_type_word_is_what_the_text_says() {
    run(&CHANGED);
}
