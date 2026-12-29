//! Tokens a replacement effect adds to a token creation (`ReplacementDef::plus`, CR 614.1a): "those tokens plus a [token]"
//! (one for the event) and "that many" or "one of each" (as many as the group it applies to), each created in the same
//! event (`replace::token_batch`). An added group meets the effects that have not yet applied to the event (CR 616.1f) and
//! not the one that added it (CR 614.5). The probes here are Academy Manufactor's "one of each" (the group made a Clue by
//! `apply`, its Food and Treasure added by `plus`), Chatterfang's "that many", Quina's "plus a" and Doubling Season's
//! "twice that many", over test tokens.

use crate::replace::token_batch;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static CLUE: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), ..cantrip_api::token!(Clue) };
static FOOD: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), ..cantrip_api::token!(Food) };
static TREASURE: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), ..cantrip_api::token!(Treasure) };
/// A token of two of the kinds at once, as a token copy of Candy Trail is.
static FOOD_CLUE: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), ..cantrip_api::token!(Food Clue) };
static SQUIRREL: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), ..cantrip_api::token!(Squirrel) };

fn kinds() -> [(Subtype, &'static CardDef); 3] {
    [(Subtype::Clue, &CLUE), (Subtype::Food, &FOOD), (Subtype::Treasure, &TREASURE)]
}

fn yours(_: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::TokenCreation(t) if t.controller == me.controller && t.count > 0)
}

fn of_a_kind(q: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    yours(q, me, p)
        && matches!(p, Proposal::TokenCreation(t) if kinds().iter().any(|&(k, _)| q.token_chars(t.token, t.copy).has_subtype(k)))
}

/// "Instead create one of each", its `apply`: the group asked for is never created (CR 614.6) - it becomes the Clues.
fn a_clue_instead(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        t.token = q.card_id(&CLUE);
        t.copy = q.token_copy(t.token, me.source);
    }
}

/// Its `plus`, asked of the group as `apply` left it (a Clue): as many Food and Treasures.
fn one_of_each(q: &dyn Query, me: &Asker, t: &TokenCreation) -> Vec<Plus> {
    [&FOOD, &TREASURE]
        .into_iter()
        .map(|def| {
            let id = q.card_id(def);
            Plus::that_many(id, q.token_copy(id, me.source), t.count)
        })
        .collect()
}

fn plus_a_squirrel(q: &dyn Query, _: &Asker, _: &TokenCreation) -> Vec<Plus> {
    vec![Plus::one(q.card_id(&SQUIRREL), None)]
}

/// "Those tokens plus a Food and a Treasure": two tokens for the event.
fn plus_a_food_and_a_treasure(q: &dyn Query, _: &Asker, _: &TokenCreation) -> Vec<Plus> {
    vec![Plus::one(q.card_id(&FOOD), None), Plus::one(q.card_id(&TREASURE), None)]
}

fn that_many_squirrels(q: &dyn Query, _: &Asker, t: &TokenCreation) -> Vec<Plus> {
    vec![Plus::that_many(q.card_id(&SQUIRREL), None, t.count)]
}

fn twice(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        t.count *= 2;
    }
}

static EACH: CardDef = CardDef {
    name: "One of each probe",
    types: TypeSet::of(&[CardType::Artifact]),
    replacements: &[ReplacementDef { plus: Some(one_of_each), ..replacement(ReplacementKind::TokenCreation, of_a_kind, a_clue_instead, "one of each") }],
    ..CardDef::BLANK
};
static PLUS_ONE: CardDef = CardDef {
    name: "Plus a Squirrel probe",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[plus_tokens(yours, plus_a_squirrel, "plus a Squirrel")],
    ..CardDef::BLANK
};
static PLUS_TWO: CardDef = CardDef {
    name: "Plus a Food and a Treasure probe",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[plus_tokens(yours, plus_a_food_and_a_treasure, "plus a Food and a Treasure")],
    ..CardDef::BLANK
};
static THAT_MANY: CardDef = CardDef {
    name: "That many Squirrels probe",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[plus_tokens(yours, that_many_squirrels, "plus that many Squirrels")],
    ..CardDef::BLANK
};
static DOUBLER: CardDef = CardDef {
    name: "Token doubler probe",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::TokenCreation, yours, twice, "twice that many")],
    ..CardDef::BLANK
};

fn choosable(q: &dyn Query, me: &Asker) -> Vec<ObjectId> {
    q.state().battlefield().iter().copied().filter(|&id| id != me.source && q.chars(id).is(CardType::Creature)).collect()
}

fn copies_of_the_chosen(q: &dyn Query, _: &Asker, object: ObjectId, t: &mut TokenCreation) {
    let values = q.copiable_values(object);
    t.token = values.card;
    t.copy = Some(values);
}

const INSTEAD: Question = Question::new("CreateCopies", "create copies instead?", "The tokens are copies of a creature you choose", "Create copies", "Create the tokens");

static CHOOSER: CardDef = CardDef {
    name: "Copies of a chosen creature probe",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[chosen_tokens(|q, me, p| yours(q, me, p) && !choosable(q, me).is_empty(), ReplacementChosen { among: choosable, apply: copies_of_the_chosen }, "copies of a creature")
        .optional(&INSTEAD)],
    ..CardDef::BLANK
};

/// A game with `cards` on the battlefield under the first player, in order, and `answers` to its questions.
fn game(cards: &[&'static CardDef], answers: Vec<Answer>) -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&CLUE, &FOOD, &TREASURE, &FOOD_CLUE, &SQUIRREL, &EACH, &PLUS_ONE, &PLUS_TWO, &THAT_MANY, &DOUBLER, &CHOOSER])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    for &def in cards {
        let id = g.state.push_obj(Obj::new(table.id_of(def), YOU, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, id);
    }
    g.state.see_statics();
    g.state.frame_push(Frame::new(FrameKind::Settle));
    let at = g.state.agenda.len() - 1;
    g.state.update_frame(at, |f| f.answers = answers.into_iter().map(|a| (None, a)).collect());
    g
}

/// The tokens a creation of `asked` makes, each with the place in `asked` it stands for; `None` where nothing replaced it.
fn create(g: &mut Game, asked: &[(&'static CardDef, PlayerId)]) -> Option<(Vec<(CardId, PlayerId)>, Vec<Option<usize>>)> {
    let asked: Vec<(CardId, Option<Copiable>, PlayerId)> = asked.iter().map(|&(def, p)| (g.cards.id_of(def), None, p)).collect();
    let frame = g.state.agenda.len() - 1;
    let mut cx = Cx { g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let out = token_batch(&mut cx, &asked);
    assert!(cx.s().agenda[frame].pending.is_none(), "every question was answered");
    out.map(|(tokens, stands)| (tokens.into_iter().map(|t| (t.card, t.controller)).collect(), stands))
}

/// How many of each of `defs` the tokens made are, in order.
fn counts(g: &Game, made: &[(CardId, PlayerId)], defs: &[&'static CardDef]) -> Vec<usize> {
    defs.iter().map(|&def| made.iter().filter(|&&(card, _)| card == g.cards.id_of(def)).count()).collect()
}

const KINDS: [&CardDef; 3] = [&CLUE, &FOOD, &TREASURE];

/// One "one of each": three Treasures asked for are three Clues, three Food and three Treasures, all in the one event
/// (Academy Manufactor's ruling) - a Treasure among them again, made as the effect says.
#[test]
fn one_of_each_makes_that_many_of_each_kind_instead() {
    let mut g = game(&[&EACH], vec![]);
    let (made, _) = create(&mut g, &[(&TREASURE, YOU); 3]).expect("replaced");
    assert_eq!(counts(&g, &made, &KINDS), [3, 3, 3]);
    assert!(made.iter().all(|&(_, p)| p == YOU));
}

/// A token of two of the kinds is never created (CR 614.6): two Food Clues are two of each, none of them a Food Clue - one
/// group, so one of each per token, not two. The Clue made in place of each token asked for stands for it, as the Food
/// and Treasure made for it do.
#[test]
fn a_token_of_two_kinds_is_replaced_by_one_of_each() {
    let mut g = game(&[&EACH], vec![]);
    let (made, stands) = create(&mut g, &[(&FOOD_CLUE, YOU); 2]).expect("replaced");
    assert_eq!(counts(&g, &made, &[&CLUE, &FOOD, &TREASURE, &FOOD_CLUE]), [2, 2, 2, 0]);
    assert!(stands.iter().all(|s| matches!(s, Some(0 | 1))));
}

/// Two: each meets the groups the other added (CR 616.1f), and none its own (CR 614.5) - three times as many of each
/// (the ruling), not an endless creation.
#[test]
fn two_of_them_make_three_times_as_many_of_each() {
    let mut g = game(&[&EACH, &EACH], vec![Answer::Index(0)]);
    let (made, _) = create(&mut g, &[(&FOOD, YOU); 2]).expect("replaced");
    assert_eq!(counts(&g, &made, &KINDS), [6, 6, 6]);
}

/// An event of two kinds: each group is made Clues, with as many Food and Treasures - two Clues and a Food are three of
/// each.
#[test]
fn a_mixed_creation_ends_with_as_many_of_each_as_it_asked_for_in_all() {
    let mut g = game(&[&EACH], vec![]);
    let (made, _) = create(&mut g, &[(&CLUE, YOU), (&CLUE, YOU), (&FOOD, YOU)]).expect("replaced");
    assert_eq!(counts(&g, &made, &KINDS), [3, 3, 3]);
}

/// A token of none of the kinds, and another player's Clue, are not replaced.
#[test]
fn other_tokens_and_other_players_tokens_are_untouched() {
    let mut g = game(&[&EACH], vec![]);
    assert!(create(&mut g, &[(&SQUIRREL, YOU)]).is_none());
    assert!(create(&mut g, &[(&CLUE, THEM)]).is_none());
}

/// "Twice that many" either side of "one of each": the added groups meet the doubler that has not applied (CR 616.1f), and
/// the doubled group meets "one of each" - two of each kind either way.
#[test]
fn a_doubler_before_or_after_one_of_each_makes_twice_as_many_of_each() {
    for first in [0, 1] {
        let mut g = game(&[&EACH, &DOUBLER], vec![Answer::Index(first)]);
        let (made, _) = create(&mut g, &[(&TREASURE, YOU)]).expect("replaced");
        assert_eq!(counts(&g, &made, &KINDS), [2, 2, 2], "with effect {first} applied first");
    }
}

/// "Plus a [token]" is one token for the event, however many groups it has, and it meets the effects that have not
/// applied: doubled when the doubler comes after, not when before.
#[test]
fn plus_one_adds_one_token_for_the_event_which_meets_the_effects_still_to_apply() {
    let mut g = game(&[&PLUS_ONE], vec![]);
    let (made, _) = create(&mut g, &[(&CLUE, YOU), (&FOOD, YOU)]).expect("replaced");
    assert_eq!(counts(&g, &made, &[&CLUE, &FOOD, &SQUIRREL]), [1, 1, 1]);
    for (first, squirrels) in [(0, 2), (1, 1)] {
        let mut g = game(&[&PLUS_ONE, &DOUBLER], vec![Answer::Index(first)]);
        let (made, _) = create(&mut g, &[(&CLUE, YOU)]).expect("replaced");
        assert_eq!(counts(&g, &made, &[&CLUE, &SQUIRREL]), [2, squirrels], "with effect {first} applied first");
    }
}

/// An effect naming two tokens for the event adds each of them once, however many groups it applies to.
#[test]
fn each_token_named_for_the_event_is_added_once() {
    let mut g = game(&[&PLUS_TWO], vec![]);
    let (made, _) = create(&mut g, &[(&CLUE, YOU), (&SQUIRREL, YOU), (&SQUIRREL, YOU)]).expect("replaced");
    assert_eq!(counts(&g, &made, &[&CLUE, &FOOD, &TREASURE, &SQUIRREL]), [1, 1, 1, 2]);
}

/// A token added for a group stands for the tokens asked for that the group stands for, in turn; one added for the event
/// stands for none (`token_batch`).
#[test]
fn what_an_added_token_stands_for() {
    let mut g = game(&[&THAT_MANY], vec![]);
    let (made, stands) = create(&mut g, &[(&CLUE, YOU), (&CLUE, YOU), (&FOOD, YOU)]).expect("replaced");
    let squirrel = g.cards.id_of(&SQUIRREL);
    let of_squirrels: Vec<Option<usize>> = made.iter().zip(&stands).filter(|((card, _), _)| *card == squirrel).map(|(_, &s)| s).collect();
    assert_eq!(of_squirrels, [Some(0), Some(1), Some(2)]);
    let mut g = game(&[&PLUS_ONE], vec![]);
    let (made, stands) = create(&mut g, &[(&CLUE, YOU)]).expect("replaced");
    assert_eq!(made.len(), 2);
    assert_eq!(stands, [Some(0), None]);
}

/// `Game::create_token_copies_for_each` says which of the copies asked for each token was created for: one each when nothing
/// replaces the creation, each further token of a doubler (CR 614.1a) and each token added for one as that one's, and none for
/// a token added to the whole event.
#[test]
fn each_token_copy_is_told_with_the_one_it_was_created_for() {
    let cases: [(&[&'static CardDef], &[(&'static CardDef, Option<usize>)]); 4] = [
        (&[], &[(&CLUE, Some(0)), (&FOOD, Some(1))]),
        (&[&DOUBLER], &[(&CLUE, Some(0)), (&CLUE, Some(0)), (&FOOD, Some(1)), (&FOOD, Some(1))]),
        (&[&THAT_MANY], &[(&CLUE, Some(0)), (&FOOD, Some(1)), (&SQUIRREL, Some(0)), (&SQUIRREL, Some(1))]),
        (&[&PLUS_ONE], &[(&CLUE, Some(0)), (&FOOD, Some(1)), (&SQUIRREL, None)]),
    ];
    for (with, expected) in cases {
        let mut g = game(with, vec![]);
        let copies = [&CLUE, &FOOD].map(|def| (Copiable::of(g.cards.id_of(def)), YOU));
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let made = cantrip_api::Game::create_token_copies_for_each(&mut cx, &copies).expect("nothing is asked");
        let mut told: Vec<(CardId, Option<usize>)> = made.iter().map(|&(token, place)| (g.state.obj(token).card, place)).collect();
        let mut expected: Vec<(CardId, Option<usize>)> = expected.iter().map(|&(def, place)| (g.cards.id_of(def), place)).collect();
        told.sort();
        expected.sort();
        assert_eq!(told, expected);
        assert!(made.iter().all(|&(token, _)| g.state.battlefield().contains(&token)));
    }
}

/// "Choose a creature and create that many tokens that are copies of it" (`ReplacementDef::chosen`): one choice for the event,
/// whatever kinds of token it was of, and the count stays.
#[test]
fn the_object_chosen_is_chosen_once_for_every_group() {
    let mut g = game(&[&CHOOSER, &SQUIRREL, &SQUIRREL], vec![]);
    let second = g.state.battlefield()[2];
    let at = g.state.agenda.len() - 1;
    g.state.update_frame(at, |f| f.answers = vec![(None, Answer::Yes), (None, Answer::Targets(vec![Target::Object(second)].into()))]);
    let (made, stands) = create(&mut g, &[(&CLUE, YOU), (&FOOD, YOU), (&FOOD, YOU)]).expect("replaced");
    assert_eq!(counts(&g, &made, &[&SQUIRREL, &CLUE, &FOOD]), [3, 0, 0]);
    assert_eq!(stands.iter().flatten().count(), 3);
}

/// With one object there is nothing to choose; declined, the tokens are the ones asked for; with none it does not apply and
/// asks nothing.
#[test]
fn one_object_is_not_asked_about_and_none_leaves_the_event() {
    let mut g = game(&[&CHOOSER, &SQUIRREL], vec![Answer::Yes]);
    let (made, _) = create(&mut g, &[(&CLUE, YOU); 2]).expect("replaced");
    assert_eq!(counts(&g, &made, &[&SQUIRREL, &CLUE]), [2, 0]);
    let mut g = game(&[&CHOOSER, &SQUIRREL], vec![Answer::No]);
    let made = create(&mut g, &[(&CLUE, YOU); 2]);
    assert!(made.is_none_or(|(made, _)| counts(&g, &made, &[&SQUIRREL, &CLUE]) == [0, 2]));
    let mut g = game(&[&CHOOSER], vec![]);
    assert!(create(&mut g, &[(&CLUE, YOU)]).is_none());
}
