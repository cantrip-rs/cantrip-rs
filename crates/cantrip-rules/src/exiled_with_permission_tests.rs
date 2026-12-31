//! "Until end of turn, you may play [a card | cards] exiled with [this]" (`Game::allow_play_exiled_with`,
//! `Playable::ExiledWith`; CR 607.2a, 611.2a, 611.2c): Raphael, Most Attitude's and Lobelia, Defender of Bag End's kind of
//! permission, over test cards. It is the ability's controller's alone; it covers the cards the object's linked ability
//! exiles after it began, and none another object exiled; it goes on when the object leaves, and a returned object is a new
//! one whose cards it never covers (CR 400.7); it ends in the cleanup step (CR 514.2); and "a card" is used up by the first
//! card played by it.

use crate::actions::priority_options;
use crate::permissions::permissions_for;
use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static TURTLE: CardDef = CardDef {
    name: "Exiled With Test Turtle",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};
static OTHER: CardDef = CardDef { name: "Exiled With Test Other", ..TURTLE };
static LAND: CardDef = CardDef { name: "Exiled With Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static SPELL: CardDef =
    CardDef { name: "Exiled With Test Spell", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], nothing), ..CardDef::BLANK };

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

struct Table {
    game: Game,
    turtle: ObjectId,
    other: ObjectId,
    /// Two lands and a sorcery of yours in your graveyard, to be exiled.
    lands: [ObjectId; 2],
    spell: ObjectId,
}

fn table() -> Table {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&TURTLE, &OTHER, &LAND, &SPELL])));
    let filler = table.id_of(&LAND);
    let mut game = Game::new(table, &Setup { decks: vec![vec![filler; 30], vec![filler; 30]], ..Default::default() });
    let put = |game: &mut Game, def: &'static CardDef, zone: Zone| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), YOU, zone));
        game.state.zone_push(zone, id);
        id
    };
    let turtle = put(&mut game, &TURTLE, Zone::BATTLEFIELD);
    let other = put(&mut game, &OTHER, Zone::BATTLEFIELD);
    let lands = [put(&mut game, &LAND, Zone::graveyard(YOU)), put(&mut game, &LAND, Zone::graveyard(YOU))];
    let spell = put(&mut game, &SPELL, Zone::graveyard(YOU));
    Table { game, turtle, other, lands, spell }
}

/// Your precombat main phase, set by hand, for asking what may be played.
fn in_main_phase(game: &mut Game) {
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// An ability of `object`'s own text, as linked abilities know it (CR 607.1).
fn linked(cx: &Cx, object: ObjectId) -> Linked {
    Linked { object, text: cx.s().obj(object).card, acquired: Acquired::OWN }
}

fn exile_with(cx: &mut Cx, card: ObjectId, by: ObjectId) -> ObjectId {
    let by = linked(cx, by);
    ops::exile_with(cx, &[card], by, false)[0]
}

fn allow(cx: &mut Cx, by: ObjectId, player: PlayerId, one: bool) {
    let by = linked(cx, by);
    cantrip_api::Game::allow_play_exiled_with(cx, by, player, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST }, one);
}

fn land_playable(cx: &mut Cx, player: PlayerId, land: ObjectId) -> bool {
    priority_options(cx, player).iter().any(|o| o.kind == ActionKind::PlayLand && o.source == Some(land))
}

fn castable(cx: &Cx, player: PlayerId, card: ObjectId) -> bool {
    permissions_for(cx, card, player).next().is_some()
}

#[test]
fn it_covers_cards_exiled_with_the_object_later_and_none_another_object_exiled() {
    let Table { mut game, turtle, other, lands, spell } = table();
    in_main_phase(&mut game);
    let mut cx = cx(&mut game);
    // Granted with nothing exiled yet: a rule of the game, it reaches the cards exiled after it began (CR 611.2c).
    allow(&mut cx, turtle, YOU, false);
    let mine = exile_with(&mut cx, lands[0], turtle);
    let spell = exile_with(&mut cx, spell, turtle);
    // Exiled by another object, or by nothing: not "exiled with" the turtle (CR 607.2a).
    let others = exile_with(&mut cx, lands[1], other);
    assert!(land_playable(&mut cx, YOU, mine));
    assert!(castable(&cx, YOU, spell));
    assert!(!land_playable(&mut cx, YOU, others));
    assert!(!castable(&cx, YOU, others));
    let plain = ops::move_to(&mut cx, others, Zone::exile(YOU));
    assert!(cx.s().obj(plain).zone.is(ZoneKind::Exile) && cx.s().obj(plain).exiled.is_none());
    assert!(!castable(&cx, YOU, plain));
    // The ability's controller's alone (CR 611.2a): the opponent may play none of them.
    assert!(!castable(&cx, THEM, spell));
    assert!(!castable(&cx, THEM, mine));
    // A card that leaves exile and comes back is a new object, exiled with nothing (CR 400.7).
    let gone = ops::move_to(&mut cx, mine, Zone::graveyard(YOU));
    let back = ops::move_to(&mut cx, gone, Zone::exile(YOU));
    assert!(!land_playable(&mut cx, YOU, back));
}

/// "Cards you own exiled with [it]" (Kayla's Music Box): a player given it may play none of the cards another player owns;
/// one exiled with another object is no more covered than by "cards".
#[test]
fn cards_you_own_covers_only_those_the_player_owns() {
    let Table { mut game, turtle, other, lands, spell } = table();
    in_main_phase(&mut game);
    let mut cx = cx(&mut game);
    let mine = exile_with(&mut cx, lands[0], turtle);
    let spell = exile_with(&mut cx, spell, turtle);
    let others = exile_with(&mut cx, lands[1], other);
    let by = linked(&cx, turtle);
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    cantrip_api::Game::allow_play_own_exiled_with(&mut cx, by, THEM, grant);
    assert!(!castable(&cx, THEM, spell));
    assert!(!castable(&cx, THEM, mine));
    // The same player, by a permission for whatever cards are exiled with it.
    allow(&mut cx, turtle, THEM, false);
    assert!(castable(&cx, THEM, spell));
    cantrip_api::Game::allow_play_own_exiled_with(&mut cx, by, YOU, grant);
    assert!(castable(&cx, YOU, spell));
    assert!(land_playable(&mut cx, YOU, mine));
    assert!(!land_playable(&mut cx, YOU, others));
}

#[test]
fn it_outlives_the_object_and_never_covers_what_the_object_exiles_once_it_has_returned() {
    let Table { mut game, turtle, lands, spell, .. } = table();
    in_main_phase(&mut game);
    let mut cx = cx(&mut game);
    allow(&mut cx, turtle, YOU, false);
    let first = exile_with(&mut cx, lands[0], turtle);
    // It leaves the battlefield: an effect of a resolved ability, the permission goes on (CR 611.2a).
    let dead = ops::move_to(&mut cx, turtle, Zone::graveyard(YOU));
    crate::settle::state_based_actions_alone(&mut cx).unwrap();
    assert!(land_playable(&mut cx, YOU, first));
    // Back on the battlefield it is a new object (CR 400.7): what it exiles now is not exiled with the one the permission
    // names (Raphael, Most Attitude's ruling), while the old one's card still is.
    let returned = ops::move_to(&mut cx, dead, Zone::BATTLEFIELD);
    let later = exile_with(&mut cx, spell, returned);
    assert!(!castable(&cx, YOU, later));
    assert!(land_playable(&mut cx, YOU, first));
    let second = exile_with(&mut cx, lands[1], returned);
    assert!(!land_playable(&mut cx, YOU, second));
}

/// "You may play one of those cards" (`PlayGrant::among`; CR 611.2a), over cards in a graveyard: playing one ends the
/// permission for the rest of its group, and leaves another group's, another player's and the card's own second permission alone.
/// Playing one by something else ends nothing but what its move ends.
#[test]
fn one_of_those_cards_is_used_up_by_the_first_played() {
    let Table { mut game, turtle, lands, spell, .. } = table();
    in_main_phase(&mut game);
    let mut cx = cx(&mut game);
    let group = |first: ObjectId| PlayGrant { lands: true, expiry: Expiry::EndOfTurn, among: Some(Among::one(first)), ..PlayGrant::CAST };
    for card in [lands[0], spell] {
        cantrip_api::Game::allow_play(&mut cx, card, YOU, group(lands[0]));
        cantrip_api::Game::allow_play(&mut cx, card, THEM, group(lands[0]));
    }
    cantrip_api::Game::allow_play(&mut cx, lands[1], YOU, group(lands[1]));
    let by = |cx: &Cx, card: ObjectId| permissions_for(cx, card, YOU).next().map(|p| p.by);
    // By something else, a permanent's way: the group stands.
    crate::permissions::use_up_permission(&mut cx, lands[0], YOU, Some(Grant::new(turtle, AbilityRef::default())));
    crate::permissions::use_up_permission(&mut cx, lands[0], YOU, None);
    assert!(castable(&cx, YOU, lands[0]) && castable(&cx, YOU, spell));
    let used = by(&cx, lands[0]);
    crate::permissions::use_up_permission(&mut cx, lands[0], YOU, used);
    assert!(!castable(&cx, YOU, spell), "one of them has been played");
    assert!(castable(&cx, YOU, lands[1]), "another group");
    assert!(castable(&cx, THEM, spell), "another player's");
}

/// "You may play up to two of those cards" (`Among::up_to_two`): the first card played leaves the rest of its group playable, the
/// second ends them, and another group's, another player's and a card played by something else take nothing off. Undone and done
/// again with the journal, the count is what it was.
#[test]
fn up_to_two_of_those_cards_are_used_up_by_the_second_played() {
    let Table { mut game, turtle, other, lands, spell } = table();
    in_main_phase(&mut game);
    let mut cx = cx(&mut game);
    let group = |first: ObjectId| PlayGrant { lands: true, expiry: Expiry::EndOfTurn, among: Some(Among::up_to_two(first)), ..PlayGrant::CAST };
    // Two groups of one ability (it resolved twice), and one of the other player's for the same cards.
    for card in [lands[0], spell, turtle] {
        cantrip_api::Game::allow_play(&mut cx, card, YOU, group(lands[0]));
        cantrip_api::Game::allow_play(&mut cx, card, THEM, group(lands[0]));
    }
    for card in [lands[1], other] {
        cantrip_api::Game::allow_play(&mut cx, card, YOU, group(lands[1]));
    }
    let left = |cx: &Cx, card: ObjectId, player: PlayerId| permissions_for(cx, card, player).next().map_or(0, |p| p.grant.among.unwrap().left.get());
    let play = |cx: &mut Cx, card: ObjectId| {
        let by = permissions_for(cx, card, YOU).next().map(|p| p.by);
        assert!(by.is_some());
        crate::permissions::use_up_permission(cx, card, YOU, by);
        ops::move_to(cx, card, Zone::graveyard(YOU));
        cx.st().permissions_retain(|p| p.what != Playable::Card(card));
    };
    // By something else: no play of the group's.
    crate::permissions::use_up_permission(&mut cx, lands[0], YOU, Some(Grant::new(other, AbilityRef::default())));
    crate::permissions::use_up_permission(&mut cx, lands[0], YOU, None);
    assert_eq!(left(&cx, spell, YOU), 2);
    let before = cx.s().permissions.clone();
    let mark = cx.s().mark();
    play(&mut cx, lands[0]);
    assert_eq!((left(&cx, spell, YOU), left(&cx, turtle, YOU)), (1, 1));
    assert_eq!((left(&cx, lands[1], YOU), left(&cx, spell, THEM)), (2, 2), "another group, another player's");
    let after = cx.s().permissions.clone();
    let redo = cx.st().step_back(mark);
    assert_eq!(cx.s().permissions, before);
    cx.st().step_forward(redo);
    assert_eq!(cx.s().permissions, after);
    play(&mut cx, spell);
    assert!(!castable(&cx, YOU, turtle), "two of them have been played");
    assert_eq!((left(&cx, lands[1], YOU), left(&cx, other, YOU), left(&cx, turtle, THEM)), (2, 2, 2));
    play(&mut cx, other);
    assert_eq!(left(&cx, lands[1], YOU), 1);
}

#[test]
fn it_ends_in_the_cleanup_step() {
    let Table { mut game, turtle, lands, .. } = table();
    in_main_phase(&mut game);
    let mut cx = cx(&mut game);
    allow(&mut cx, turtle, YOU, false);
    let exiled = exile_with(&mut cx, lands[0], turtle);
    assert!(land_playable(&mut cx, YOU, exiled));
    crate::turn::cleanup(&mut cx).unwrap();
    assert!(cx.s().permissions.is_empty());
    in_main_phase(cx.g);
    assert!(!land_playable(&mut cx, YOU, exiled));
}

/// Runs the game to your first precombat main phase with priority, after `setup` and with the turtle's land and sorcery
/// exiled with it; plays the land by the permission; and says whether the sorcery may still be cast by one.
fn after_playing_one(setup: impl Fn(&mut Cx, ObjectId)) -> bool {
    let Table { mut game, turtle, lands, spell, .. } = table();
    let (land, spell) = {
        let mut cx = cx(&mut game);
        let land = exile_with(&mut cx, lands[0], turtle);
        let spell = exile_with(&mut cx, spell, turtle);
        setup(&mut cx, turtle);
        (land, spell)
    };
    let mut played = false;
    for _ in 0..200 {
        game.run();
        let r = game.pending().cloned().expect("a question");
        if r.player == YOU && game.state.turn.active == YOU && game.state.turn.step() == Step::PrecombatMain {
            let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
            if !played {
                let option = options.iter().find(|o| o.kind == ActionKind::PlayLand && o.source == Some(land)).expect("the exiled land offered");
                game.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
                played = true;
                continue;
            }
            assert!(game.state.obj(game.state.obj(land).became.unwrap()).zone.is(ZoneKind::Battlefield));
            return options.iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell));
        }
        let answer = match &r.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { .. } => Answer::Attack(Vec::new()),
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            other => panic!("unexpected {other:?}"),
        };
        game.answer(r.id, r.player, answer).unwrap();
    }
    panic!("your main phase never came");
}

#[test]
fn a_card_is_used_up_by_the_first_card_played_by_it() {
    // "You may play a card exiled with [it]": the land played, the sorcery may not be cast too.
    assert!(!after_playing_one(|cx, turtle| allow(cx, turtle, YOU, true)));
    // "Cards": both.
    assert!(after_playing_one(|cx, turtle| allow(cx, turtle, YOU, false)));
    // Two triggers' permissions, each for a card: one is used, the other lets the sorcery be cast.
    assert!(after_playing_one(|cx, turtle| {
        allow(cx, turtle, YOU, true);
        allow(cx, turtle, YOU, true);
    }));
}

/// Casting a spell by "a card" uses it up as it is cast (CR 601.2a); "cards" goes on.
#[test]
fn a_spell_cast_by_a_card_uses_it_up() {
    for one in [true, false] {
        let Table { mut game, turtle, spell, .. } = table();
        let spell = {
            let mut cx = cx(&mut game);
            let spell = exile_with(&mut cx, spell, turtle);
            allow(&mut cx, turtle, YOU, one);
            spell
        };
        let mut cast = false;
        for _ in 0..200 {
            game.run();
            let r = game.pending().cloned().expect("a question");
            if r.player == YOU && game.state.turn.active == YOU && game.state.turn.step() == Step::PrecombatMain {
                let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
                let option = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell)).expect("the exiled sorcery offered");
                game.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
                game.run();
                cast = true;
                break;
            }
            let answer = match &r.kind {
                RequestKind::Priority { .. } => Answer::Pass,
                RequestKind::DeclareAttackers { .. } => Answer::Attack(Vec::new()),
                RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
                other => panic!("unexpected {other:?}"),
            };
            game.answer(r.id, r.player, answer).unwrap();
        }
        assert!(cast);
        assert!(game.state.obj(spell).became.is_some_and(|s| game.state.obj(s).zone.is(ZoneKind::Stack)));
        assert_eq!(game.state.permissions.is_empty(), one);
    }
}

fn upkeep(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    if matches!(event, Event::StepBegan { step: Step::Upkeep }) { Fired::PLAIN } else { None }
}

/// "Exile [your one spell card]. You may play that card. You may cast a spell from among cards exiled with this without paying
/// its mana cost."
fn exile_and_give_two(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let with_this = g.linked(item);
    let spells: Vec<ObjectId> = g.state().zone(Zone::graveyard(YOU)).iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    for card in g.exile_with(&spells, with_this, false) {
        g.allow_play(card, YOU, PlayGrant::CAST);
        g.allow_play_exiled_with(with_this, YOU, PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, ..PlayGrant::CAST }, true);
    }
    Ok(())
}

static COURT: CardDef = CardDef { name: "Exiled With Test Court", abilities: &[triggered(when_asked(EventMask::STEP_BEGAN, upkeep), exile_and_give_two, "")], ..TURTLE };
static DEAR: CardDef = CardDef { name: "Exiled With Test Dear Spell", cost: cost("{5}").mana, ..SPELL };

/// One ability's permission for a card and its permission for one of the cards exiled with its source are two ways of casting that
/// card (CR 601.3), and the caster chooses which (CR 601.2b): with no mana, the one that asks for none.
#[test]
fn a_permission_for_one_card_stands_beside_the_same_abilitys_for_the_cards_exiled_with_it() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&COURT, &LAND, &DEAR])));
    let filler = table.id_of(&LAND);
    let mut game = Game::new(table, &Setup { decks: vec![vec![filler; 30], vec![filler; 30]], ..Default::default() });
    for (def, zone) in [(&COURT, Zone::BATTLEFIELD), (&DEAR, Zone::graveyard(YOU))] {
        let id = game.state.push_obj(Obj::new(table.id_of(def), YOU, zone));
        game.state.zone_push(zone, id);
    }
    for _ in 0..200 {
        game.run();
        let r = game.pending().cloned().expect("a question");
        let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
        if r.player == YOU && game.state.turn.active == YOU && game.state.turn.step() == Step::PrecombatMain {
            let casts: Vec<_> = options.iter().filter(|o| o.kind == ActionKind::CastSpell).collect();
            assert_eq!(casts.len(), 2);
            assert_ne!(casts[0].granted_by, casts[1].granted_by);
            let free = casts.iter().find(|o| o.granted_by.is_some_and(|g| g.ability == AbilityRef::among_exiled(table.id_of(&COURT)))).expect("the free cast offered");
            game.answer(r.id, r.player, Answer::Act(Action::of(free))).unwrap();
            game.run();
            assert_eq!(game.state.stack.len(), 1);
            return;
        }
        game.answer(r.id, r.player, Answer::Pass).unwrap();
    }
    panic!("your main phase never came");
}
