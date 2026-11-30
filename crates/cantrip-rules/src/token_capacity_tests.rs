//! The limit on the tokens a creation makes a player (`ops::MOST_TOKENS_A_PLAYER_CONTROLS`, 512; `docs/rules-exceptions.md`
//! RX-11, KI-180): a creation makes each player the first of their tokens that enter, up to the room their own tokens leave
//! them (phased-out ones among them; nontoken permanents not counted), and none at the limit, never crashing and never
//! wrapping to a different count; another player's creations are not held to it, and a token taken by a control-changing
//! effect is kept. Below the limit every count is exact. The counts doublers make are checked at `replace::token_batch` (no
//! tokens made), the room at real creations.

use crate::ops::{MOST_TOKENS_A_PLAYER_CONTROLS, token_room, tokens_asked};
use crate::replace::token_batch;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const LIMIT: usize = MOST_TOKENS_A_PLAYER_CONTROLS;

static SOLDIER: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), ..cantrip_api::token!(Soldier) };
static FILLER: CardDef = CardDef { name: "Token limit filler", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static SQUIRREL: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), ..cantrip_api::token!(Squirrel) };
/// A token that would be a copy of an instant is not created (CR 111.5).
static INSTANT: CardDef = CardDef { name: "Token limit instant", types: TypeSet::of(&[CardType::Instant]), ..CardDef::BLANK };

fn yours(_: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::TokenCreation(t) if t.controller == me.controller && t.count > 0)
}

/// "Twice that many", in plain arithmetic: the core holds the count it is handed (`replace::normalize`).
fn twice(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        t.count *= 2;
    }
}

/// "Three times that many" (Ojer Taq), in plain arithmetic.
fn three_times(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        t.count *= 3;
    }
}

static DOUBLER: CardDef = CardDef {
    name: "Token limit doubler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::TokenCreation, yours, twice, "twice that many")],
    ..CardDef::BLANK
};
static TRIPLER: CardDef = CardDef {
    name: "Token limit tripler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::TokenCreation, yours, three_times, "three times that many")],
    ..CardDef::BLANK
};

/// "Those tokens plus that many Squirrels" (Chatterfang's), a group an effect adds (`PlusCount::ForTheGroup`).
fn that_many_squirrels(q: &dyn Query, _: &Asker, t: &TokenCreation) -> Vec<Plus> {
    vec![Plus::that_many(q.card_id(&SQUIRREL), None, t.count)]
}

static THAT_MANY: CardDef = CardDef {
    name: "Token limit Squirrels",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[plus_tokens(yours, that_many_squirrels, "plus that many Squirrels")],
    ..CardDef::BLANK
};

/// A two-player game with `doublers` doublers of yours on the battlefield (then `then`), and every ordering question
/// answered with the first effect: they are all alike.
fn game(doublers: usize, then: &[&'static CardDef]) -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&SOLDIER, &FILLER, &SQUIRREL, &INSTANT, &DOUBLER, &TRIPLER, &THAT_MANY])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    for def in std::iter::repeat_n(&DOUBLER, doublers).chain(then.iter().copied()) {
        put(&mut g, def, YOU, false);
    }
    g.state.see_statics();
    g.state.frame_push(Frame::new(FrameKind::Settle));
    let at = g.state.agenda.len() - 1;
    let answers = doublers + then.len();
    g.state.update_frame(at, |f| f.answers = (0..answers).map(|_| (None, Answer::Index(0))).collect());
    g
}

fn put(g: &mut Game, def: &'static CardDef, player: PlayerId, token: bool) -> ObjectId {
    let mut obj = Obj::new(g.cards.id_of(def), player, Zone::BATTLEFIELD);
    obj.token = token;
    let id = g.state.push_obj(obj);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

/// `player` comes to control `n` Soldier tokens already on the battlefield.
fn tokens(g: &mut Game, player: PlayerId, n: usize) -> Vec<ObjectId> {
    (0..n).map(|_| put(g, &SOLDIER, player, true)).collect()
}

fn cx(g: &mut Game) -> Cx<'_> {
    let frame = g.state.agenda.len() - 1;
    Cx { g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// How many tokens `asked` of your Soldiers make, as the replacements count them.
fn made(g: &mut Game, asked: usize) -> usize {
    let soldier = (g.cards.id_of(&SOLDIER), None, YOU);
    let (tokens, _) = token_batch(&mut cx(g), &vec![soldier; asked]).expect("replaced");
    assert!(g.state.agenda.last().unwrap().pending.is_none(), "every question was answered");
    tokens.len()
}

/// A real creation of `n` Soldiers for `player`.
fn create(g: &mut Game, player: PlayerId, n: u32) -> Vec<ObjectId> {
    let soldier = g.cards.id_of(&SOLDIER);
    crate::ops::create_tokens(&mut cx(g), soldier, player, n, false).unwrap()
}

/// Up to the limit the count is exact: eight doublers make 256 tokens of one - past 255, where a `u8` would wrap - seven
/// 384 of three, and nine 512, the limit itself; ten would make 1,024, and make 512.
#[test]
fn doublers_up_to_the_limit_are_exact() {
    assert_eq!(LIMIT, 512);
    assert_eq!(made(&mut game(8, &[]), 1), 256);
    assert_eq!(made(&mut game(7, &[]), 3), 384);
    assert_eq!(made(&mut game(9, &[]), 1), 512);
    assert_eq!(made(&mut game(10, &[]), 1), LIMIT);
}

/// Past 255 a real creation is whole: 256 Soldiers asked for are 256 made.
#[test]
fn a_creation_past_255_is_whole() {
    let mut g = game(0, &[]);
    assert_eq!(create(&mut g, YOU, 256).len(), 256);
    assert_eq!(token_room(&g.state, YOU), LIMIT - 256);
}

/// Forty doublers ask for 2^40 tokens of one, past what a `u32` holds: the count never wraps (to none, as `t.count *= 2`
/// would after the 32nd), and a tripler after thirty-one of them never overflows. As many are made as the limit allows.
#[test]
fn doublers_of_doublers_never_wrap_the_count() {
    assert_eq!(made(&mut game(40, &[]), 1), LIMIT);
    assert_eq!(made(&mut game(31, &[&TRIPLER]), 1), LIMIT);
}

/// A count asked for past the limit is a list no longer than it, made before any replacement (`tokens_asked`).
#[test]
fn a_count_past_the_limit_is_asked_for_as_the_limit() {
    assert_eq!(tokens_asked(u32::MAX), LIMIT);
    assert_eq!(tokens_asked(LIMIT as u32 + 1), LIMIT);
    assert_eq!(tokens_asked(7), 7);
}

/// Two short of the limit, two Soldiers are both made and bring you to it; one short, two are one. At the limit a
/// creation - even one asking for `u32::MAX` - makes none, and nothing panics.
#[test]
fn a_creation_makes_what_fits_under_the_limit_and_none_at_it() {
    for (there, want) in [(LIMIT - 2, 2), (LIMIT - 1, 1)] {
        let mut g = game(0, &[]);
        tokens(&mut g, YOU, there);
        assert_eq!(create(&mut g, YOU, 2).len(), want, "with {there} tokens");
        assert_eq!(token_room(&g.state, YOU), 0);
        assert!(create(&mut g, YOU, u32::MAX).is_empty());
        assert_eq!(g.state.battlefield().len(), LIMIT);
    }
}

/// With a doubler, two short of the limit: three Soldiers doubled are six, and the first two of them are made.
#[test]
fn a_replaced_creation_makes_the_first_that_fit() {
    let mut g = game(1, &[]);
    tokens(&mut g, YOU, LIMIT - 2);
    let created = create(&mut g, YOU, 3);
    assert_eq!(created.len(), 2);
    assert!(created.iter().all(|&id| g.state.obj(id).token && g.state.obj(id).zone.is(ZoneKind::Battlefield)));
    assert_eq!(token_room(&g.state, YOU), 0);
}

/// The tokens asked for come before the ones an effect adds: with room for four, three Soldiers and "that many
/// Squirrels" are the three Soldiers and one Squirrel; with room for three, no Squirrel.
#[test]
fn the_tokens_asked_for_are_made_before_the_ones_an_effect_adds() {
    for (room, squirrels) in [(4, 1), (3, 0)] {
        let mut g = game(0, &[&THAT_MANY]);
        tokens(&mut g, YOU, LIMIT - room);
        let (soldier, squirrel) = (g.cards.id_of(&SOLDIER), g.cards.id_of(&SQUIRREL));
        let kinds: Vec<CardId> = create(&mut g, YOU, 3).iter().map(|&id| g.state.obj(id).card).collect();
        let want: Vec<CardId> = [soldier; 3].into_iter().chain(std::iter::repeat_n(squirrel, squirrels)).collect();
        assert_eq!(kinds, want, "with room for {room}");
    }
}

/// The limit is each player's: you at it, their creation is whole, and yours still makes none.
#[test]
fn a_player_at_the_limit_never_stops_an_opponents_tokens() {
    let mut g = game(0, &[]);
    tokens(&mut g, YOU, LIMIT);
    assert_eq!(create(&mut g, THEM, 3).len(), 3);
    assert_eq!(token_room(&g.state, THEM), LIMIT - 3);
    assert!(create(&mut g, YOU, 1).is_empty());
}

/// One creation of several players' tokens judges each player's by their own room: with room for one of yours and all of
/// theirs, three of yours and two of theirs, asked for in turns, are your first and both of theirs.
#[test]
fn a_creation_for_several_players_judges_each_by_their_own_room() {
    let mut g = game(0, &[]);
    tokens(&mut g, YOU, LIMIT - 1);
    let soldier = g.cards.id_of(&SOLDIER);
    let asked = [(soldier, THEM), (soldier, YOU), (soldier, YOU), (soldier, THEM), (soldier, YOU)];
    let created = crate::ops::create_tokens_batch(&mut cx(&mut g), &asked, false, None, &[]).unwrap();
    let whose: Vec<PlayerId> = created.iter().map(|&id| g.state.obj(id).controller).collect();
    assert_eq!(whose, vec![THEM, YOU, THEM]);
}

/// A phased-out token still counts toward its controller's limit: one short of it with one of them phased out, two
/// Soldiers are one.
#[test]
fn phased_out_tokens_count() {
    let mut g = game(0, &[]);
    let yours = tokens(&mut g, YOU, LIMIT - 1);
    crate::phasing::phase_out(&mut cx(&mut g), &yours[..1], None, false);
    assert!(g.state.zone(Zone::PHASED_OUT).contains(&yours[0]));
    assert_eq!(token_room(&g.state, YOU), 1);
    assert_eq!(create(&mut g, YOU, 2).len(), 1);
}

/// Nontoken permanents are not counted: three hundred of them leave you all your room.
#[test]
fn nontoken_permanents_are_not_counted() {
    let mut g = game(0, &[]);
    for _ in 0..300 {
        put(&mut g, &FILLER, YOU, false);
    }
    assert_eq!(token_room(&g.state, YOU), LIMIT);
    assert_eq!(create(&mut g, YOU, 3).len(), 3);
}

/// The limit is on creating: at it, you gain control of their token and keep it - controlling one past the limit - and
/// still create none; they create again.
#[test]
fn a_token_taken_past_the_limit_is_kept_and_creates_none() {
    let mut g = game(0, &[]);
    tokens(&mut g, YOU, LIMIT);
    let theirs = tokens(&mut g, THEM, 1)[0];
    let source = put(&mut g, &FILLER, YOU, false);
    cantrip_api::Game::add_effect(&mut cx(&mut g), source, theirs, EffectKind::Control(YOU), Duration::EndOfTurn);
    assert_eq!(g.state.obj(theirs).controller, YOU);
    assert!(g.state.battlefield().contains(&theirs), "a token taken is never removed");
    assert_eq!(token_room(&g.state, YOU), 0);
    assert!(create(&mut g, YOU, 1).is_empty());
    assert_eq!(create(&mut g, THEM, 1).len(), 1);
}

/// A token that is not created takes no room: two short of the limit, a copy of an instant and two Soldiers asked for
/// together are the two Soldiers.
#[test]
fn a_token_that_is_not_created_leaves_its_room_to_the_next() {
    let mut g = game(0, &[]);
    tokens(&mut g, YOU, LIMIT - 2);
    let (instant, soldier) = (g.cards.id_of(&INSTANT), g.cards.id_of(&SOLDIER));
    let asked = [(instant, YOU), (soldier, YOU), (soldier, YOU)];
    let created = crate::ops::create_tokens_batch(&mut cx(&mut g), &asked, false, None, &[]).unwrap();
    assert_eq!(created.len(), 2);
    assert!(created.iter().all(|&id| g.state.obj(id).card == soldier));
}
