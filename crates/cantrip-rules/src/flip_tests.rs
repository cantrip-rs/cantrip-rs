//! Flip cards (CR 710), over test cards: a flipped permanent has the flipped half's name, type line, text, power and toughness
//! and the card's own mana cost and colors; flipping happens once; flipped is a status, so no copy takes it, while whatever a
//! flipped permanent becomes a copy of is read through its own flipped half; and a new object is unflipped. The scenarios show
//! the same with the five cards of the Kamigawa block that brought it. A flipped merged permanent is in `merge_tests`.

use crate::ops;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static MONK: CardDef = CardDef {
    name: "Flip Test Monk",
    cost: mana("{2}{W}"),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Monk]),
    power: Some(1),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[ability(TAP, nothing, "{T}: Nothing happens.")],
    flip: Some(&SAINT),
    ..CardDef::BLANK
};
/// Its flipped half, with the card's own cost and colors, as cantrip-oracle writes it (CR 710.1c).
static SAINT: CardDef = CardDef {
    name: "Flip Test Saint",
    cost: mana("{2}{W}"),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Spirit]),
    power: Some(5),
    toughness: Some(6),
    keywords: Keywords::of(&[Keyword::Trample]),
    ..CardDef::BLANK
};
/// Another flip card, whose flipped half is no creature.
static PUPIL: CardDef = CardDef {
    name: "Flip Test Pupil",
    cost: mana("{U}"),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    flip: Some(&ESSENCE),
    ..CardDef::BLANK
};
static ESSENCE: CardDef = CardDef {
    name: "Flip Test Essence",
    cost: mana("{U}"),
    types: TypeSet::of(&[CardType::Enchantment]),
    ..CardDef::BLANK
};
static BEAR: CardDef = CardDef {
    name: "Flip Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};

/// "At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it."
static BANDIT: CardDef = CardDef {
    name: "Flip Test Bandit",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    abilities: &[triggered(
        cantrip_mechanics::triggers::EACH_END_STEP,
        cantrip_mechanics::effects::may_flip_this,
        "At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it.",
    )
    .condition(cantrip_mechanics::effects::two_or_more_counters_on_this::<{ CounterKind::Ki as usize }>)],
    flip: Some(&LORD),
    ..CardDef::BLANK
};
static LORD: CardDef =
    CardDef { name: "Flip Test Lord", types: TypeSet::of(&[CardType::Creature]), power: Some(3), toughness: Some(3), ..CardDef::BLANK };

fn game() -> (Game, &'static CardTable) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&MONK, &PUPIL, &BEAR, &BANDIT])));
    // Enough to draw an opening hand from: a player who could not loses as the game first looks (CR 704.5b).
    let deck = vec![table.id_of(&BEAR); 10];
    let mut game = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    (game, table)
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(game: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), YOU, zone));
    game.state.zone_push(zone, id);
    id
}

fn flips(cx: &Cx, id: ObjectId) -> usize {
    cx.g.log.iter().filter(|r| matches!(r.event, Event::Flipped { object } if object == id)).count()
}

/// CR 710.1b-c, 710.2: name, type line, text, power and toughness are the flipped half's; mana cost, mana value and color the
/// card's. It is the same object with the timestamp it had: only transforming and converting renew one (CR 613.7g).
#[test]
fn a_flipped_permanent_has_its_flipped_half_and_the_cards_cost_and_color() {
    let (mut game, table) = game();
    let monk = put(&mut game, &MONK, Zone::BATTLEFIELD);
    let cx = &mut cx(&mut game);
    let before = cx.chars(monk);
    assert_eq!((before.name, before.power, before.toughness), ("Flip Test Monk", Some(1), Some(2)));
    assert_eq!(before.abilities().count(), 1);
    let timestamp = cx.s().obj(monk).timestamp;
    ops::flip(cx, monk);
    let after = cx.chars(monk);
    assert_eq!((after.name, after.power, after.toughness), ("Flip Test Saint", Some(5), Some(6)));
    assert!(after.has(Keyword::Trample) && !after.has(Keyword::Flying));
    assert_eq!(after.abilities().count(), 0);
    assert!(after.has_subtype(Subtype::Spirit) && !after.has_subtype(Subtype::Monk));
    assert_eq!(after.colors, ColorSet::of(Color::White));
    assert_eq!(cx.mana_value(monk), 3);
    let obj = cx.s().obj(monk);
    assert_eq!((obj.timestamp, obj.card), (timestamp, table.id_of(&MONK)));
}

/// CR 710.4: flipping is one way, and a second time nothing happens - no event, no way back.
#[test]
fn a_flipped_permanent_does_not_flip_again() {
    let (mut game, _) = game();
    let monk = put(&mut game, &MONK, Zone::BATTLEFIELD);
    let cx = &mut cx(&mut game);
    ops::flip(cx, monk);
    ops::flip(cx, monk);
    assert_eq!(flips(cx, monk), 1);
    assert_eq!(cx.chars(monk).name, "Flip Test Saint");
}

/// CR 110.5d: only a permanent has the status. A flip card in a hand is not flipped, and has its normal characteristics (CR
/// 710.2).
#[test]
fn a_card_that_is_no_permanent_does_not_flip() {
    let (mut game, _) = game();
    let monk = put(&mut game, &MONK, Zone::hand(YOU));
    let cx = &mut cx(&mut game);
    ops::flip(cx, monk);
    assert!(!cx.s().obj(monk).flipped);
    assert_eq!(flips(cx, monk), 0);
    assert_eq!(cx.chars(monk).name, "Flip Test Monk");
}

/// CR 710.4, 400.7: once it leaves the battlefield the new object is unflipped, while what is known of the permanent it was is
/// its flipped half (CR 603.10a, 608.2h).
#[test]
fn a_flipped_permanent_that_leaves_is_a_new_unflipped_object() {
    let (mut game, _) = game();
    let monk = put(&mut game, &MONK, Zone::BATTLEFIELD);
    let cx = &mut cx(&mut game);
    ops::flip(cx, monk);
    let card = ops::move_to(cx, monk, Zone::graveyard(YOU));
    assert!(!cx.s().obj(card).flipped);
    assert_eq!(cx.chars(card).name, "Flip Test Monk");
    let was = cx.chars(monk);
    assert_eq!((was.name, was.power), ("Flip Test Saint", Some(5)));
}

/// CR 110.5, 707.2: flipped is no copiable value. A token that is a copy of a flipped permanent is not flipped and has the
/// normal half, and being a copy of the whole card it can flip.
#[test]
fn a_token_copy_of_a_flipped_permanent_is_unflipped_and_can_flip() {
    let (mut game, table) = game();
    let monk = put(&mut game, &MONK, Zone::BATTLEFIELD);
    let cx = &mut cx(&mut game);
    ops::flip(cx, monk);
    let values = cx.copiable_values(monk);
    assert_eq!(values.card, table.id_of(&MONK));
    let token = ops::create_token_copies(cx, values, YOU, 1).expect("nothing is asked")[0];
    assert!(!cx.s().obj(token).flipped);
    assert_eq!(cx.chars(token).name, "Flip Test Monk");
    ops::flip(cx, token);
    assert_eq!((cx.chars(token).name, cx.chars(token).power), ("Flip Test Saint", Some(5)));
}

/// CR 110.5c, 707.3 (the Tomoya example): a flipped permanent that becomes a copy keeps the status, so it has the flipped half
/// of a flip card it copies, and of anything else what that is; and once the copy effect ends it has its own flipped half.
#[test]
fn a_flipped_permanent_that_copies_a_flip_card_has_that_cards_flipped_half() {
    let (mut game, _) = game();
    let monk = put(&mut game, &MONK, Zone::BATTLEFIELD);
    let pupil = put(&mut game, &PUPIL, Zone::BATTLEFIELD);
    let bear = put(&mut game, &BEAR, Zone::BATTLEFIELD);
    let cx = &mut cx(&mut game);
    ops::flip(cx, monk);
    let values = cx.copiable_values(pupil);
    cantrip_api::Game::become_copy(cx, monk, monk, values, values, Duration::Indefinite);
    let c = cx.chars(monk);
    assert_eq!(c.name, "Flip Test Essence");
    assert!(c.is(CardType::Enchantment) && !c.is(CardType::Creature));
    assert_eq!(c.colors, ColorSet::of(Color::Blue));
    let values = cx.copiable_values(bear);
    cantrip_api::Game::become_copy(cx, monk, monk, values, values, Duration::Indefinite);
    assert_eq!((cx.chars(monk).name, cx.chars(monk).power), ("Flip Test Bear", Some(2)));
    assert!(cx.s().obj(monk).flipped);
}

/// The other way round: a permanent that is no flip card and is flipped shows nothing of it (CR 110.5b) until it is a copy of
/// one, and one that is not flipped copies the normal half of a flipped permanent.
#[test]
fn any_permanent_keeps_the_status_and_none_is_given_it_by_a_copy() {
    let (mut game, _) = game();
    let monk = put(&mut game, &MONK, Zone::BATTLEFIELD);
    let bear = put(&mut game, &BEAR, Zone::BATTLEFIELD);
    let other = put(&mut game, &BEAR, Zone::BATTLEFIELD);
    let cx = &mut cx(&mut game);
    ops::flip(cx, monk);
    ops::flip(cx, bear);
    assert_eq!(cx.chars(bear).name, "Flip Test Bear");
    let values = cx.copiable_values(monk);
    cantrip_api::Game::become_copy(cx, monk, bear, values, values, Duration::Indefinite);
    assert_eq!(cx.chars(bear).name, "Flip Test Saint");
    cantrip_api::Game::become_copy(cx, monk, other, values, values, Duration::Indefinite);
    assert_eq!(cx.chars(other).name, "Flip Test Monk");
}

/// CR 708.2, 708.8: a face-down permanent has the characteristics that made it so, flipped or not; the status stays, and shows
/// as it is turned face up.
#[test]
fn a_face_down_permanent_keeps_the_status() {
    let (mut game, _) = game();
    let monk = put(&mut game, &MONK, Zone::hand(YOU));
    let cx = &mut cx(&mut game);
    let down = cantrip_api::Game::put_onto_battlefield_face_down(cx, monk, YOU, FaceDown::Manifested, false).expect("nothing is asked").expect("it enters");
    ops::flip(cx, down);
    let c = cx.chars(down);
    assert_eq!((c.name, c.power, c.toughness), ("", Some(2), Some(2)));
    ops::turn_face_up(cx, down, YOU);
    assert_eq!(cx.chars(down).name, "Flip Test Saint");
}

/// CR 702.26a, 110.5: phasing out and in changes no other status.
#[test]
fn a_permanent_that_phases_out_is_flipped_as_it_phases_in() {
    let (mut game, _) = game();
    let monk = put(&mut game, &MONK, Zone::BATTLEFIELD);
    let cx = &mut cx(&mut game);
    ops::flip(cx, monk);
    crate::phasing::phase_out(cx, &[monk], None, false);
    assert!(!cx.s().battlefield().contains(&monk));
    crate::phasing::phase_in_returning(cx);
    assert!(cx.s().obj(monk).flipped);
    assert_eq!(cx.chars(monk).name, "Flip Test Saint");
}

/// CR 110.5b, 710.2: put onto the battlefield flipped, a flip card is its flipped half from the start, as the event that tells
/// its entering has it, and it did not become flipped; a card that is no flip card enters as itself.
#[test]
fn a_card_put_onto_the_battlefield_flipped_enters_as_its_flipped_half() {
    let (mut game, _) = game();
    let monk = put(&mut game, &MONK, Zone::graveyard(YOU));
    let bear = put(&mut game, &BEAR, Zone::graveyard(YOU));
    let cx = &mut cx(&mut game);
    let saint = ops::put_onto_battlefield_flipped(cx, monk, YOU).expect("nothing is asked");
    assert!(cx.s().battlefield().contains(&saint));
    assert_eq!(cx.chars(saint).name, "Flip Test Saint");
    assert_eq!(flips(cx, saint), 0);
    let bear = ops::put_onto_battlefield_flipped(cx, bear, YOU).expect("nothing is asked");
    assert!(cx.s().battlefield().contains(&bear));
    assert_eq!(cx.chars(bear).name, "Flip Test Bear");
}

/// Both halves are one card: a decklist that names either deals it, and only the whole card is what an unflipped object names.
#[test]
fn the_table_knows_both_halves_as_one_card() {
    let (_, table) = game();
    let (monk, saint, bear) = (table.id_of(&MONK), table.id_of(&SAINT), table.id_of(&BEAR));
    assert_eq!(table.fronts[saint.0 as usize], Some(monk));
    assert_eq!((table.linked_card(saint), table.linked_card(monk)), (monk, monk));
    assert_eq!((table.unflipped(saint), table.unflipped(monk), table.unflipped(bear)), (monk, monk, bear));
    assert_eq!((table.half_up(monk, true), table.half_up(monk, false), table.half_up(bear, true)), (saint, monk, bear));
}

/// "If there are two or more ki counters on this creature, you may flip it" (CR 603.4, 608.2d): nothing is asked with one counter,
/// or of one that is flipped already (which has the flipped half's abilities), and a no leaves it as it is.
#[test]
fn a_creature_with_two_ki_counters_may_be_flipped_at_the_end_step() {
    let play = |counters: i32, flipped: bool, answer: Answer| {
        let (mut game, _) = game();
        while !game.state.agenda.is_empty() {
            game.state.frame_remove(0);
        }
        game.state.update_turn(|t| t.set_step(Step::End));
        let bandit = put(&mut game, &BANDIT, Zone::BATTLEFIELD);
        cantrip_api::Game::add_counters_by(&mut cx(&mut game), YOU, bandit, CounterKind::Ki, counters);
        if flipped {
            game.state.update_obj(bandit, |o| o.flipped = true);
        }
        game.state.frame_push(Frame::new(FrameKind::BeginStep));
        let mut asked = 0;
        for _ in 0..20 {
            game.run();
            let Some(r) = game.pending().cloned() else { break };
            let reply = if matches!(r.kind, RequestKind::Priority { .. }) {
                if game.state.turn.step() == Step::End && game.state.stack.is_empty() {
                    break;
                }
                Answer::Pass
            } else {
                asked += 1;
                answer.clone()
            };
            game.answer(r.id, r.player, reply).expect("a legal answer");
        }
        (asked, game.chars(bandit).name)
    };
    assert_eq!(play(2, false, Answer::Yes), (1, "Flip Test Lord"));
    assert_eq!(play(2, false, Answer::No), (1, "Flip Test Bandit"));
    assert_eq!(play(1, false, Answer::Yes), (0, "Flip Test Bandit"));
    assert_eq!(play(2, true, Answer::Yes), (0, "Flip Test Lord"));
}
