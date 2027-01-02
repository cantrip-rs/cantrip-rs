//! An exchange of text boxes (CR 612.5, 701.12h) as a permanent enters: what of an object is its text box, what stays the object's, and
//! what later effects do to either. Over test cards; the scenarios of Deadpool, Trading Card show it in games.

use crate::ops;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);

/// "As this enters, exchange its text box and another creature's": the creature that entered last.
fn exchanges(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    let other = g.state().battlefield().iter().copied().filter(|&id| id != entering.object && g.chars(id).is(CardType::Creature)).next_back();
    if let Some(other) = other {
        g.exchange_text_as_enters(entering, other);
    }
    Ok(())
}

fn elf_or_other(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let size = if view.words(source).subtype(Subtype::Elf) == Subtype::Elf { 5 } else { 9 };
    chars.power = Some(size);
    chars.toughness = Some(size);
}

static TRADER: CardDef = CardDef {
    name: "Text Box Test Trader",
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Mutant]),
    power: Some(5),
    toughness: Some(3),
    enters: Some(exchanges),
    enters_exchanging_text: true,
    ..CardDef::BLANK
};
/// Its keyword and what defines its size are of its text box; the size is 5/5 while its text says "Elf", 9/9 otherwise, and 0/1 without.
static ELF: CardDef = CardDef {
    name: "Text Box Test Elf",
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Elf]),
    keywords: Keywords::of(&[Keyword::Flying]),
    statics: &[characteristic_defining(Layer::PtDefine, elf_or_other, "This creature is 5/5.").lost_pt(0, 1)],
    ..CardDef::BLANK
};
static BEAR: CardDef = CardDef {
    name: "Text Box Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Bear]),
    keywords: Keywords::of(&[Keyword::Trample]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};

/// A creature for {G} with devoid (CR 702.114a).
static DRONE: CardDef = CardDef { name: "Text Box Test Drone", oracle: true, cost: mana("{G}"), keywords: Keywords::NONE, devoid: true, ..BEAR };

fn game() -> (Game, &'static CardTable) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&TRADER, &ELF, &BEAR, &DRONE, &BLUE_TRADER])));
    (Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() }), table)
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn tokens(cx: &mut Cx, values: Copiable, count: u32) -> Vec<ObjectId> {
    ops::create_token_copies(cx, values, YOU, count).expect("nothing is asked")
}

fn token(cx: &mut Cx, def: &'static CardDef) -> ObjectId {
    let values = Copiable::of(cx.cards().id_of(def));
    tokens(cx, values, 1)[0]
}

/// The name, the text's name and the size.
fn seen(cx: &Cx, id: ObjectId) -> (&'static str, &'static str, Option<i32>, Option<i32>) {
    let c = cx.chars(id);
    (c.name, cx.cards().get(c.text).name, c.power, c.toughness)
}

fn evolve(cx: &mut Cx, id: ObjectId, from: Subtype, to: Subtype) {
    cantrip_api::Game::add_effect(cx, id, id, EffectKind::ChangeText { from: Word::Subtype(from), to: Word::Subtype(to) }, Duration::Indefinite);
}

/// The keyword and the ability that defines the size go with the text box; name, types and printed size stay (CR 612.5, 208.2a). Undone,
/// both have their own again.
#[test]
fn an_exchange_moves_the_rules_text_alone_and_is_undone() {
    let (mut game, _) = game();
    let cx = &mut cx(&mut game);
    let elf = token(cx, &ELF);
    assert_eq!(seen(cx, elf), (ELF.name, ELF.name, Some(5), Some(5)));
    let mark = cx.s().mark();
    let trader = token(cx, &TRADER);
    assert_eq!(seen(cx, trader), (TRADER.name, ELF.name, Some(5), Some(5)));
    assert_eq!(seen(cx, elf), (ELF.name, TRADER.name, Some(0), Some(1)));
    assert!(cx.chars(trader).keywords.has(Keyword::Flying) && !cx.chars(elf).keywords.has(Keyword::Flying));
    assert!(cx.chars(trader).has_subtype(Subtype::Mutant) && !cx.chars(trader).has_subtype(Subtype::Elf));
    cx.st().rollback(mark);
    assert_eq!(seen(cx, elf), (ELF.name, ELF.name, Some(5), Some(5)));
    assert!(cx.chars(elf).keywords.has(Keyword::Flying));
}

static BLUE_TRADER: CardDef = CardDef { name: "Text Box Test Blue Trader", oracle: true, cost: mana("{U}"), ..TRADER };

/// Devoid is of the text box (CR 702.114a, 612.5): the creature that gets it is colorless, and the one that gave it has its mana cost's
/// color. A copy whose colors an exception says has no devoid to give (CR 707.9d), and keeps those colors.
#[test]
fn devoid_goes_with_the_text_box() {
    let (green, red) = (ColorSet::of(Color::Green), ColorSet::of(Color::Red));
    let colors = |cx: &Cx, id| (cx.chars(id).colors, cx.chars(id).has(Keyword::Devoid));
    let (mut game, table) = game();
    let cx = &mut cx(&mut game);
    let drone = token(cx, &DRONE);
    assert_eq!(colors(cx, drone), (ColorSet::NONE, true));
    let trader = token(cx, &BLUE_TRADER);
    assert_eq!((colors(cx, trader), colors(cx, drone)), ((ColorSet::NONE, true), (green, false)));
    let painted = tokens(cx, Copiable::of(table.id_of(&DRONE)).colored(red), 1)[0];
    let trader = token(cx, &BLUE_TRADER);
    assert_eq!((colors(cx, trader), colors(cx, painted)), ((ColorSet::of(Color::Blue), false), (red, false)));
}

/// CR 612.1, 612.2, 613.7: a text changed before the exchange goes as it was changed; a change made to the creature that gave it doesn't
/// follow it, and one made after to the creature that got it changes it.
#[test]
fn changed_words_go_with_the_text_and_later_changes_apply_to_the_text_there_now() {
    let (mut game, _) = game();
    let cx = &mut cx(&mut game);
    let elf = token(cx, &ELF);
    evolve(cx, elf, Subtype::Elf, Subtype::Goblin);
    assert_eq!(cx.chars(elf).power, Some(9));
    let trader = token(cx, &TRADER);
    assert_eq!(cx.chars(trader).power, Some(9));
    assert!(cx.chars(elf).has_subtype(Subtype::Goblin));

    let elf = token(cx, &ELF);
    let trader = token(cx, &TRADER);
    evolve(cx, elf, Subtype::Elf, Subtype::Goblin);
    assert_eq!(cx.chars(trader).power, Some(5));
    evolve(cx, trader, Subtype::Elf, Subtype::Goblin);
    assert_eq!(cx.chars(trader).power, Some(9));
}

/// The text box is no copiable value (CR 707.2), and a copy effect, in layer 1, changes everything but it (CR 613.1a, 613.1c).
#[test]
fn a_copy_has_the_printed_text_and_a_later_copy_effect_leaves_the_exchanged_one() {
    let (mut game, table) = game();
    let cx = &mut cx(&mut game);
    let elf = token(cx, &ELF);
    let trader = token(cx, &TRADER);
    let copy = tokens(cx, cx.copiable_values(elf), 1)[0];
    assert_eq!(seen(cx, copy), (ELF.name, ELF.name, Some(5), Some(5)));
    let bear = Copiable::of(table.id_of(&BEAR));
    cantrip_api::Game::become_copy(cx, trader, trader, bear, bear, Duration::Indefinite);
    assert_eq!(seen(cx, trader), (BEAR.name, ELF.name, Some(5), Some(5)));
    assert!(cx.chars(trader).keywords.has(Keyword::Flying) && !cx.chars(trader).keywords.has(Keyword::Trample));
}

/// A second exchange gives on the text a creature got in the first, and each lasts whatever becomes of the other creature.
#[test]
fn a_text_box_is_exchanged_again_and_outlasts_the_creature_it_came_from() {
    let (mut game, _) = game();
    let cx = &mut cx(&mut game);
    let elf = token(cx, &ELF);
    let first = token(cx, &TRADER);
    let bear = token(cx, &BEAR);
    let second = token(cx, &TRADER);
    assert_eq!((seen(cx, bear).1, seen(cx, second).1), (TRADER.name, BEAR.name));
    // The one that entered last is the second Trader, with the Bear's text.
    let third = token(cx, &TRADER);
    assert_eq!((seen(cx, second).1, seen(cx, third).1), (TRADER.name, BEAR.name));
    cantrip_api::Game::return_to_hand(cx, &[elf, second]);
    assert_eq!((seen(cx, first).1, seen(cx, third).1), (ELF.name, BEAR.name));
}

/// Two entering at once exchange one after the other (CR 616.1, 614.12a): the second gets what the first gave, and neither chooses the
/// other, which is not on the battlefield.
#[test]
fn two_entering_together_exchange_with_one_creature_in_turn() {
    let (mut game, table) = game();
    let cx = &mut cx(&mut game);
    let elf = token(cx, &ELF);
    let both = tokens(cx, Copiable::of(table.id_of(&TRADER)), 2);
    assert_eq!([seen(cx, both[0]).1, seen(cx, both[1]).1, seen(cx, elf).1], [ELF.name, TRADER.name, TRADER.name]);
}

/// What a copy's exception gives it is granted, no part of its text box (CR 113.1a, 612.3): it stays, and the other doesn't get it.
#[test]
fn an_exception_of_a_copy_stays_with_the_copy() {
    let (mut game, table) = game();
    let cx = &mut cx(&mut game);
    let elf = token(cx, &ELF);
    let trader = tokens(cx, Copiable::of(table.id_of(&TRADER)).with_keyword(Keyword::Haste), 1)[0];
    assert!(cx.chars(trader).keywords.has(Keyword::Haste) && cx.chars(trader).keywords.has(Keyword::Flying));
    assert!(!cx.chars(elf).keywords.has(Keyword::Haste));
}

/// Losing all abilities, in layer 6, takes those of an exchanged text box (CR 613.1f), one that began before the exchange too.
#[test]
fn all_abilities_lost_before_the_exchange_are_lost_after_it() {
    let (mut game, _) = game();
    let cx = &mut cx(&mut game);
    let bear = token(cx, &BEAR);
    cantrip_api::Game::add_effect(cx, bear, bear, EffectKind::LoseAllAbilities, Duration::Indefinite);
    let trader = token(cx, &TRADER);
    assert!(cx.chars(trader).keywords.has(Keyword::Trample));
    assert!(cx.chars(bear).lost_all && seen(cx, bear).1 == TRADER.name);
}
