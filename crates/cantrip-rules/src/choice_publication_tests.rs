//! A choice made as one of several players asked in turn is published as it is made (`Event::Chose`, CR 101.4b), over a test
//! permanent whose abilities have each player choose in turn order inside `Game::choosing_in_turn` and then act together, as
//! "each player sacrifices a creature" does (CR 101.4): the later player's question is asked with the earlier player's
//! choice already in the history, before what was chosen is acted on. A card chosen in a hand is recorded as the object it
//! is, which the other seat may not look at (CR 101.4a: chosen face down). The record is undone with the answer, and the
//! earlier answer can't be changed once a later player is being asked. Outside the turns nothing is published: one player's
//! own choice, and choices made in secret; but votes cast in secret and then revealed are, all together, once the last is cast
//! (`ChoicesTold::Together`). Every answer is round-tripped by `Game::verify`.

use crate::{Cx, Game, Setup};
use crate::actions::priority_options;
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static BEAR: CardDef = CardDef {
    name: "Choice Publication Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};

/// Each player in turn order chooses `purpose`'s cards among `of` theirs, then they are acted on together by `act`.
fn each_player_chooses(
    g: &mut dyn cantrip_api::Game,
    item: &StackItem,
    purpose: Purpose,
    of: fn(&dyn cantrip_api::Game, PlayerId) -> Vec<ObjectId>,
) -> Result<Vec<(PlayerId, ObjectId)>, Suspend> {
    let mut chosen = Vec::new();
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| {
        for p in g.state().apnap().collect::<Vec<_>>() {
            let cards = of(&*g, p);
            let ask = RequestKind::choose_cards(item.object, purpose, cards.clone(), cards, 1, false, "");
            if let Answer::Cards(cards) = g.ask(p, ask)? {
                chosen.extend(cards.into_iter().map(|c| (p, c)));
            }
        }
        Ok(())
    })?;
    Ok(chosen)
}

fn creatures(g: &dyn cantrip_api::Game, p: PlayerId) -> Vec<ObjectId> {
    g.permanents_of(p).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect()
}

fn hand(g: &dyn cantrip_api::Game, p: PlayerId) -> Vec<ObjectId> {
    g.state().zone(Zone::hand(p)).to_vec()
}

/// "Each player sacrifices a creature of their choice."
fn each_player_sacrifices(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = each_player_chooses(g, item, Purpose::Sacrifice, creatures)?;
    g.sacrifice_each(&chosen);
    Ok(())
}

/// "Each player discards a card of their choice."
fn each_player_discards(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen: Vec<ObjectId> = each_player_chooses(g, item, Purpose::Discard, hand)?.into_iter().map(|(_, c)| c).collect();
    g.discard_together(&chosen);
    Ok(())
}

/// "Each player may tap this; then it is tapped if anyone said yes." A "you may" each player answers in turn.
fn each_player_may(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let mut any = false;
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| {
        for p in g.state().apnap().collect::<Vec<_>>() {
            any |= matches!(g.ask(p, RequestKind::May { source: item.object, purpose: Purpose::Optional })?, Answer::Yes);
        }
        Ok(())
    })?;
    if any {
        g.tap(item.object);
    }
    Ok(())
}

const PAY: Question = Question::new("Pay", "pay {cost}?", "", "Pay {cost}", "Decline");

/// "Each player may pay {0}." A payment each player is asked in turn.
fn each_player_may_pay(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| {
        for p in g.state().apnap().collect::<Vec<_>>() {
            g.may_pay(g.item_asker(item, p), item.object, cost("{0}"), &PAY)?;
        }
        Ok(())
    })
}

/// "Look at the top two cards of your library, then put them back in any order." Where looked-at cards go is not published,
/// even asked among the players' turns.
fn arrange_the_top_two(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let top: Vec<ObjectId> = g.state().zone(Zone::library(item.controller)).iter().take(2).copied().collect();
    let destinations = vec![Destination { kind: DestinationKind::LibraryTop, min: 0, max: u32::MAX, eligible: top.clone() }];
    let ask = RequestKind::DistributeCards { source: item.object, cards: top, destinations, may_shuffle: false };
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| g.ask(item.controller, ask.clone()).map(drop))
}

/// "Each player puts each creature they control on their choice of the top or bottom of their library."
fn each_player_puts_their_creatures_on_top_or_bottom(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| {
        for p in g.state().apnap().collect::<Vec<_>>() {
            let cards = creatures(&*g, p);
            let pile = |kind| Destination { kind, min: 0, max: u32::MAX, eligible: cards.clone() };
            let destinations = vec![pile(DestinationKind::LibraryTop), pile(DestinationKind::LibraryBottom)];
            g.ask(p, RequestKind::DistributeCards { source: item.object, cards: cards.clone(), destinations, may_shuffle: false })?;
        }
        Ok(())
    })
}

/// "Secretly choose Human or Goblin." A creature type chosen is not published, even asked among the players' turns (A
/// Killer Among Us chooses one in secret).
fn choose_a_creature_type(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let ask = RequestKind::ChooseSubtype { source: item.object, choices: vec![Subtype::Human, Subtype::Goblin], purpose: WordUse::Chosen };
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| g.ask(item.controller, ask.clone()).map(drop))
}

const PUT_IT_BACK: Question = Question::new("PutOnTop", "put {subject} on top of your library?", "", "Put it back", "Keep it");

/// "You may put [the first card in your hand] on top of your library." A "you may" about a card in a hidden zone is not
/// published, even asked among the players' turns: its answer would say something of the card.
fn may_put_a_hand_card_back(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.state().zone(Zone::hand(item.controller))[0];
    let ask = RequestKind::May { source: item.object, purpose: Purpose::AskMove(&PUT_IT_BACK, card) };
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| g.ask(item.controller, ask.clone()).map(drop))
}

/// "Sacrifice a creature." One player's own choice as their ability resolves: it shows in what it does, and is not published.
fn you_sacrifice_a_creature(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = creatures(&*g, item.controller);
    let ask = RequestKind::choose_cards(item.object, Purpose::Sacrifice, cards.clone(), cards, 1, false, "");
    if let Answer::Cards(chosen) = g.ask(item.controller, ask)? {
        g.sacrifice(item.controller, &chosen);
    }
    Ok(())
}

/// "Each player secretly chooses a number from 0 to 3. Then those numbers are revealed, and each player loses life equal to
/// the number they chose." A secret choice is asked outside `Game::choosing_in_turn`: no choice is told to anyone, and the
/// numbers come out in what follows (the life lost).
fn each_player_secretly_chooses_a_number(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let mut losses = Vec::new();
    for p in g.state().apnap().collect::<Vec<_>>() {
        if let Answer::Announce(n) = g.ask(p, RequestKind::ChooseNumber { source: item.object, least: 0, most: 3, heading: "Secretly choose a number" })? {
            losses.push((p, n as i32));
        }
    }
    g.lose_life_together(&losses);
    Ok(())
}

/// "Each player secretly votes for a player, then those votes are revealed. Each player loses 1 life for each vote they got. Then
/// each player sacrifices a creature of their choice."
fn each_player_secretly_votes_for_a_player(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let mut losses = Vec::new();
    g.choosing_in_turn(ChoicesTold::Together, &mut |g| {
        for p in g.state().apnap().collect::<Vec<_>>() {
            if !g.still_in_game(p) {
                continue;
            }
            let candidates = g.state().apnap().collect();
            if let Answer::Player(voted) = g.ask(p, RequestKind::ChoosePlayer { source: item.object, candidates, verb: "gets your vote", amount: 0, subject: None })? {
                losses.push((voted, 1));
            }
        }
        Ok(())
    })?;
    g.lose_life_together(&losses);
    each_player_sacrifices(g, item)
}

/// "Each player secretly chooses a number 0 or greater, then all players reveal those numbers. Each player loses 1 life for each
/// player who chose a number greater than theirs."
fn each_player_reveals_a_number(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let mut numbers = Vec::new();
    g.choosing_in_turn(ChoicesTold::Together, &mut |g| {
        for p in g.state().apnap().collect::<Vec<_>>() {
            if g.still_in_game(p) {
                let ask = RequestKind::ChooseNumber { source: item.object, least: 0, most: u32::MAX, heading: "Secretly choose a number" };
                let Answer::Announce(n) = g.ask(p, ask)? else { unreachable!("a number") };
                numbers.push((p, n));
            }
        }
        Ok(())
    })?;
    let losses: Vec<_> = numbers.iter().map(|&(p, n)| (p, numbers.iter().filter(|&&(_, other)| other > n).count() as i32)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

const SACRIFICE: u8 = 0;
const DISCARD: u8 = 1;
const MAY: u8 = 2;
const MAY_PAY: u8 = 3;
const ARRANGE: u8 = 4;
const CREATURE_TYPE: u8 = 5;
const MAY_ABOUT_A_HAND_CARD: u8 = 6;
const YOU_SACRIFICE: u8 = 7;
const SECRET_NUMBERS: u8 = 8;
const SECRET_VOTES: u8 = 9;
const TOP_OR_BOTTOM: u8 = 10;
const REVEALED_NUMBERS: u8 = 11;

static SOURCE: CardDef = CardDef {
    name: "Choice Publication Test Source",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(cost("{0}"), each_player_sacrifices, "{0}: Each player sacrifices a creature of their choice."),
        ability(cost("{0}"), each_player_discards, "{0}: Each player discards a card of their choice."),
        ability(cost("{0}"), each_player_may, "{0}: Each player may tap this."),
        ability(cost("{0}"), each_player_may_pay, "{0}: Each player may pay {0}."),
        ability(cost("{0}"), arrange_the_top_two, "{0}: Look at the top two cards of your library, then put them back in any order."),
        ability(cost("{0}"), choose_a_creature_type, "{0}: Secretly choose Human or Goblin."),
        ability(cost("{0}"), may_put_a_hand_card_back, "{0}: You may put a card from your hand on top of your library."),
        ability(cost("{0}"), you_sacrifice_a_creature, "{0}: Sacrifice a creature."),
        ability(cost("{0}"), each_player_secretly_chooses_a_number, "{0}: Each player secretly chooses a number from 0 to 3. Then those numbers are revealed, and each player loses that much life."),
        ability(cost("{0}"), each_player_secretly_votes_for_a_player, "{0}: Each player secretly votes for a player, then those votes are revealed. Each player loses 1 life for each vote they got. Then each player sacrifices a creature of their choice."),
        ability(cost("{0}"), each_player_puts_their_creatures_on_top_or_bottom, "{0}: Each player puts each creature they control on their choice of the top or bottom of their library."),
        ability(cost("{0}"), each_player_reveals_a_number, "{0}: Each player secretly chooses a number 0 or greater, then all players reveal those numbers. Each player loses 1 life for each player who chose a number greater than theirs."),
    ],
    ..CardDef::BLANK
};

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let mut obj = Obj::new(g.cards.id_of(def), owner, zone);
    obj.timestamp = g.state.timestamp();
    let id = g.state.push_obj(obj);
    g.state.zone_push(zone, id);
    id
}

/// Two bears each on the battlefield and two in each hand, the source on your battlefield, your main phase.
struct Position {
    g: Game,
    source: ObjectId,
    yours: [ObjectId; 2],
    theirs: [ObjectId; 2],
    your_hand: [ObjectId; 2],
}

fn position() -> Position {
    position_of(2)
}

/// `position` with `players` players, those past the second with nothing.
fn position_of(players: usize) -> Position {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &SOURCE])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&BEAR); 10]; players], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.number = 3;
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.verify = true;
    let source = put(&mut g, &SOURCE, YOU, Zone::BATTLEFIELD);
    let yours = [put(&mut g, &BEAR, YOU, Zone::BATTLEFIELD), put(&mut g, &BEAR, YOU, Zone::BATTLEFIELD)];
    let theirs = [put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD), put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD)];
    let your_hand = [put(&mut g, &BEAR, YOU, Zone::hand(YOU)), put(&mut g, &BEAR, YOU, Zone::hand(YOU))];
    put(&mut g, &BEAR, THEM, Zone::hand(THEM));
    put(&mut g, &BEAR, THEM, Zone::hand(THEM));
    Position { g, source, yours, theirs, your_hand }
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// Activates `index` of `source` and passes priority until something other than priority or the payment is asked: the
/// first player's question as the ability resolves.
fn activate_and_resolve(g: &mut Game, source: ObjectId, index: u8) -> Request {
    let option = priority_options(&mut cx(g), YOU)
        .into_iter()
        .find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(source) && o.index == index)
        .expect("offered");
    let r = next(g);
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    loop {
        let r = next(g);
        match &r.kind {
            RequestKind::PayCosts { options, .. } => {
                let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("it costs nothing").clone();
                g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
            }
            RequestKind::Priority { .. } => g.answer(r.id, r.player, Answer::Pass).expect("a legal answer"),
            _ => return r,
        }
    }
}

/// The choices recorded so far, in order.
fn chose(g: &Game) -> Vec<(PlayerId, ObjectId, ChoiceMade, ChosenTo)> {
    g.log.iter().filter_map(|r| match r.event {
        Event::Chose { player, source, choice, to } => Some((player, source, choice, to)),
        _ => None,
    }).collect()
}

/// The active player's creature is published as they choose it, and the other player is asked knowing it, before anything
/// is sacrificed; both are sacrificed together once the second has chosen.
#[test]
fn the_first_players_creature_is_in_the_history_as_the_second_player_chooses() {
    let Position { mut g, source, yours, theirs, .. } = position();
    let first = activate_and_resolve(&mut g, source, SACRIFICE);
    assert_eq!(first.player, YOU, "the active player chooses first (CR 101.4)");
    assert!(chose(&g).is_empty(), "nothing is chosen yet");
    g.answer(first.id, YOU, Answer::Cards(vec![yours[0]])).expect("a legal answer");

    let second = next(&mut g);
    assert_eq!(second.player, THEM);
    assert!(matches!(second.kind, RequestKind::ChooseCards { purpose: Purpose::Sacrifice, .. }));
    assert_eq!(chose(&g), vec![(YOU, source, ChoiceMade::Object(yours[0]), ChosenTo::Sacrifice)]);
    assert!(g.state.zone(Zone::BATTLEFIELD).contains(&yours[0]), "chosen, not yet sacrificed");

    // The choice is binding: the earlier player's question is answered and gone (CR 101.4).
    assert!(g.answer(first.id, YOU, Answer::Cards(vec![yours[1]])).is_err());

    g.answer(second.id, THEM, Answer::Cards(vec![theirs[1]])).expect("a legal answer");
    assert_eq!(
        chose(&g),
        vec![(YOU, source, ChoiceMade::Object(yours[0]), ChosenTo::Sacrifice), (THEM, source, ChoiceMade::Object(theirs[1]), ChosenTo::Sacrifice)]
    );
    let gone = |id: ObjectId| !g.state.zone(Zone::BATTLEFIELD).contains(&id);
    assert!(gone(yours[0]) && gone(theirs[1]) && !gone(yours[1]) && !gone(theirs[0]));
}

/// A card chosen in a hand is recorded as the object it is, which the other player may not look at: what a seat that does not
/// see it is told is that a card was chosen (CR 101.4a).
#[test]
fn a_card_chosen_in_a_hand_is_one_the_other_seat_may_not_see() {
    let Position { mut g, source, your_hand, .. } = position();
    let first = activate_and_resolve(&mut g, source, DISCARD);
    g.answer(first.id, YOU, Answer::Cards(vec![your_hand[1]])).expect("a legal answer");
    let second = next(&mut g);
    assert_eq!(second.player, THEM);
    assert_eq!(chose(&g), vec![(YOU, source, ChoiceMade::Object(your_hand[1]), ChosenTo::Discard)]);
    assert!(crate::hidden_from(&g.state, THEM, your_hand[1]), "still in a hand the other seat may not look at");
    assert!(!crate::hidden_from(&g.state, YOU, your_hand[1]));
}

/// The record goes with the answer: back up the game tree to before it, it is not there; answered again, it is.
#[test]
fn undoing_the_answer_takes_the_choice_back_out_of_the_history() {
    let Position { mut g, source, yours, .. } = position();
    let first = activate_and_resolve(&mut g, source, SACRIFICE);
    let before = g.at;
    g.answer(first.id, YOU, Answer::Cards(vec![yours[1]])).expect("a legal answer");
    next(&mut g);
    assert_eq!(chose(&g).len(), 1);
    g.goto(before);
    assert!(chose(&g).is_empty());
    assert_eq!(g.pending().map(|r| r.player), Some(YOU));
    g.answer(first.id, YOU, Answer::Cards(vec![yours[0]])).expect("a legal answer");
    next(&mut g);
    assert_eq!(chose(&g), vec![(YOU, source, ChoiceMade::Object(yours[0]), ChosenTo::Sacrifice)]);
}

/// The game tree moving back over the answer and forward again (`Game::goto` undoing to the common ancestor and redoing down,
/// as the AI's search moves through a resolution) gives the same history: the choice is in it once, as it was, with the
/// second player asked again.
#[test]
fn redoing_the_answer_puts_the_same_choice_back() {
    let Position { mut g, source, yours, .. } = position();
    let first = activate_and_resolve(&mut g, source, SACRIFICE);
    let before = g.at;
    g.answer(first.id, YOU, Answer::Cards(vec![yours[1]])).expect("a legal answer");
    let second = next(&mut g);
    let after = g.at;
    let told = chose(&g);
    assert_eq!(told, vec![(YOU, source, ChoiceMade::Object(yours[1]), ChosenTo::Sacrifice)]);
    g.goto(before);
    assert!(chose(&g).is_empty());
    g.goto(after);
    assert_eq!(chose(&g), told);
    assert_eq!(g.pending().map(|r| (r.id, r.player)), Some((second.id, THEM)));
}

/// A "you may" and a payment each player is asked in turn are published as answered, before the next player answers.
#[test]
fn a_you_may_and_a_payment_are_published_as_answered() {
    let Position { mut g, source, .. } = position();
    let first = activate_and_resolve(&mut g, source, MAY);
    g.answer(first.id, YOU, Answer::No).expect("a legal answer");
    let second = next(&mut g);
    assert_eq!(second.player, THEM);
    assert_eq!(chose(&g), vec![(YOU, source, ChoiceMade::May(false, Target::None), ChosenTo::Choose)]);
    g.answer(second.id, THEM, Answer::No).expect("a legal answer");

    let Position { mut g, source, .. } = position();
    let first = activate_and_resolve(&mut g, source, MAY_PAY);
    assert!(matches!(first.kind, RequestKind::UnlessPays { .. }));
    g.answer(first.id, YOU, Answer::Act(Action::of(&ActionOption::simple(ActionKind::DeclineCost)))).expect("declining");
    let second = next(&mut g);
    assert_eq!(second.player, THEM);
    assert_eq!(chose(&g), vec![(YOU, source, ChoiceMade::Paid(false), ChosenTo::Choose)]);
}

/// What the rules keep hidden is not published, though asked as a spell or ability resolves: where looked-at cards go (an
/// arrangement of a library's top), and the answer to a "you may" about a card in a hidden zone. Each is answered, the ability resolves, and the history holds no choice.
#[test]
fn a_hidden_arrangement_and_a_you_may_about_a_hidden_card_are_not_published() {
    let Position { mut g, source, .. } = position();
    let r = activate_and_resolve(&mut g, source, ARRANGE);
    let RequestKind::DistributeCards { cards, .. } = &r.kind else { panic!("{:?}", r.kind) };
    let mut order = cards.clone();
    order.reverse();
    g.answer(r.id, YOU, Answer::Placements { placements: vec![order], shuffle: false }).expect("a legal answer");
    g.run();
    assert!(chose(&g).is_empty(), "where looked-at cards go is not published");

    let Position { mut g, source, .. } = position();
    let r = activate_and_resolve(&mut g, source, MAY_ABOUT_A_HAND_CARD);
    assert!(matches!(r.kind, RequestKind::May { purpose: Purpose::AskMove(..), .. }));
    g.answer(r.id, YOU, Answer::No).expect("a legal answer");
    g.run();
    assert!(chose(&g).is_empty(), "a \"you may\" about a card in a hand is not published");
}

/// Which end of a library each permanent goes to is published as the next player chooses (CR 101.4b), in the order they were
/// offered: the order they are put there in is told to no one (CR 401.4).
#[test]
fn the_end_of_a_library_each_permanent_goes_to_is_published_without_the_order() {
    for order in [[0, 1], [1, 0]] {
        let Position { mut g, source, yours, .. } = position();
        let r = activate_and_resolve(&mut g, source, TOP_OR_BOTTOM);
        let top = order.map(|i| yours[i]).to_vec();
        g.answer(r.id, YOU, Answer::Placements { placements: vec![top, Vec::new()], shuffle: false }).expect("a legal answer");
        assert_eq!(next(&mut g).player, THEM);
        let told = yours.map(|id| (YOU, source, ChoiceMade::Object(id), ChosenTo::PutOnTop)).to_vec();
        assert_eq!(chose(&g), told);
    }
    let Position { mut g, source, yours, .. } = position();
    let r = activate_and_resolve(&mut g, source, TOP_OR_BOTTOM);
    g.answer(r.id, YOU, Answer::Placements { placements: vec![vec![yours[1]], vec![yours[0]]], shuffle: false }).expect("a legal answer");
    assert_eq!(next(&mut g).player, THEM);
    assert_eq!(chose(&g), vec![
        (YOU, source, ChoiceMade::Object(yours[0]), ChosenTo::PutOnBottom),
        (YOU, source, ChoiceMade::Object(yours[1]), ChosenTo::PutOnTop),
    ]);
}

/// A creature type chosen among the turns is published as anything else chosen there is (CR 101.4b).
#[test]
fn a_creature_type_chosen_in_turn_is_published() {
    let Position { mut g, source, .. } = position();
    let r = activate_and_resolve(&mut g, source, CREATURE_TYPE);
    assert!(matches!(r.kind, RequestKind::ChooseSubtype { .. }));
    g.answer(r.id, YOU, Answer::Subtype(Subtype::Goblin)).expect("a legal answer");
    g.run();
    assert!(matches!(chose(&g)[..], [(YOU, _, ChoiceMade::Subtype(Subtype::Goblin), _)]), "{:?}", chose(&g));
}

/// One player's own choice as their ability resolves is announced by nothing but what it does: no choice is published.
#[test]
fn a_single_players_own_choice_is_not_published() {
    let Position { mut g, source, yours, .. } = position();
    let r = activate_and_resolve(&mut g, source, YOU_SACRIFICE);
    assert!(matches!(r.kind, RequestKind::ChooseCards { purpose: Purpose::Sacrifice, .. }));
    g.answer(r.id, YOU, Answer::Cards(vec![yours[1]])).expect("a legal answer");
    g.run();
    assert!(!g.state.zone(Zone::BATTLEFIELD).contains(&yours[1]), "sacrificed");
    assert!(chose(&g).is_empty(), "a single player's own choice is not published");
}

/// Players who each choose a number in secret, in turn, are asked outside `Game::choosing_in_turn`: as the second player
/// chooses nothing of the first's is published, and nothing is afterwards either - the numbers come out in the life lost.
#[test]
fn numbers_chosen_in_secret_in_turn_are_not_published() {
    let Position { mut g, source, .. } = position();
    let (yours, theirs) = (g.state.player(YOU).life, g.state.player(THEM).life);
    let first = activate_and_resolve(&mut g, source, SECRET_NUMBERS);
    assert_eq!(first.player, YOU);
    assert!(matches!(first.kind, RequestKind::ChooseNumber { .. }));
    g.answer(first.id, YOU, Answer::Announce(2)).expect("a legal answer");
    let second = next(&mut g);
    assert_eq!(second.player, THEM);
    assert!(chose(&g).is_empty(), "the first player's number is not told to the second");
    g.answer(second.id, THEM, Answer::Announce(3)).expect("a legal answer");
    g.run();
    assert!(chose(&g).is_empty());
    assert_eq!((g.state.player(YOU).life, g.state.player(THEM).life), (yours - 2, theirs - 3), "revealed in what follows");
}

const THIRD: PlayerId = PlayerId(2);

/// The votes told so far: who voted, and for whom.
fn votes(g: &Game) -> Vec<(PlayerId, PlayerId)> {
    chose(g).into_iter().filter_map(|(by, _, choice, _)| if let ChoiceMade::Player(p) = choice { Some((by, p)) } else { None }).collect()
}

fn vote(g: &mut Game, by: PlayerId, for_whom: PlayerId) {
    let r = next(g);
    assert!(matches!(r.kind, RequestKind::ChoosePlayer { .. }), "a vote, not {:?}", r.kind);
    assert_eq!(r.player, by, "in turn order");
    g.answer(r.id, by, Answer::Player(for_whom)).expect("a legal vote");
}

/// Votes cast in secret and then revealed: while one is still to be cast the history says nothing of any, not even that it was
/// cast; once the last is in, every one is there, by voter, before anything the vote brings about.
#[test]
fn votes_cast_in_secret_are_all_told_once_the_last_is_cast() {
    let Position { mut g, source, .. } = position_of(3);
    activate_and_resolve(&mut g, source, SECRET_VOTES);
    let before = g.log.len();
    vote(&mut g, YOU, THEM);
    next(&mut g);
    assert_eq!(g.log.len(), before, "nothing says a vote was cast");
    vote(&mut g, THEM, THIRD);
    next(&mut g);
    assert_eq!(g.log.len(), before, "nor a second");
    vote(&mut g, THIRD, THEM);
    let r = next(&mut g);
    assert!(matches!(r.kind, RequestKind::ChooseCards { purpose: Purpose::Sacrifice, .. }), "the next sentence");
    assert_eq!(votes(&g), vec![(YOU, THEM), (THEM, THIRD), (THIRD, THEM)]);
    let at = |is: fn(&Event) -> bool| g.log.iter().position(|r| is(&r.event)).expect("recorded");
    assert!(at(|e| matches!(e, Event::Chose { .. })) < at(|e| matches!(e, Event::LifeChange { .. })), "revealed, then the life is lost");
    // The question after the votes is answered: the run is done again, and tells each vote once.
    let RequestKind::ChooseCards { cards, .. } = &r.kind else { unreachable!() };
    g.answer(r.id, r.player, Answer::Cards(vec![cards[0]])).expect("a legal answer");
    next(&mut g);
    assert_eq!(votes(&g).len(), 3);
}

/// The game tree moving back over a secret vote and forward again (as a search moves through it) tells nothing of it, and once
/// the votes are in they are told as they were cast on that line.
#[test]
fn a_secret_vote_undone_and_redone_stays_secret() {
    let Position { mut g, source, .. } = position();
    activate_and_resolve(&mut g, source, SECRET_VOTES);
    let first = g.at;
    vote(&mut g, YOU, THEM);
    let second = g.at;
    vote(&mut g, THEM, YOU);
    let done = g.at;
    assert_eq!(votes(&g), vec![(YOU, THEM), (THEM, YOU)]);
    g.goto(second);
    assert!(chose(&g).is_empty(), "not told while the second vote is out");
    g.goto(first);
    vote(&mut g, YOU, YOU);
    assert!(chose(&g).is_empty());
    vote(&mut g, THEM, YOU);
    assert_eq!(votes(&g), vec![(YOU, YOU), (THEM, YOU)]);
    g.goto(done);
    assert_eq!(votes(&g), vec![(YOU, THEM), (THEM, YOU)]);
}

/// A player who concedes in the middle of the vote (CR 104.3a, 800.4a) has no vote if they had yet to cast it, and one they cast
/// stands; either way nothing of any vote is told until the last is in.
#[test]
fn a_concession_in_the_middle_of_a_secret_vote_reveals_nothing() {
    // The second voter concedes as they are asked: the third is asked, knowing of no vote.
    let Position { mut g, source, .. } = position_of(3);
    activate_and_resolve(&mut g, source, SECRET_VOTES);
    vote(&mut g, YOU, THIRD);
    g.concede(THEM);
    assert_eq!(next(&mut g).player, THIRD);
    assert!(chose(&g).is_empty());
    vote(&mut g, THIRD, YOU);
    assert_eq!(votes(&g), vec![(YOU, THIRD), (THIRD, YOU)]);
    // The second voter concedes once they have voted, as the third is asked: the question is asked again.
    let Position { mut g, source, .. } = position_of(3);
    activate_and_resolve(&mut g, source, SECRET_VOTES);
    vote(&mut g, YOU, YOU);
    vote(&mut g, THEM, THIRD);
    g.concede(THEM);
    assert_eq!(next(&mut g).player, THIRD);
    assert!(chose(&g).is_empty());
    vote(&mut g, THIRD, YOU);
    assert_eq!(votes(&g), vec![(YOU, YOU), (THEM, THIRD), (THIRD, YOU)]);
    // The last voter concedes instead of voting: the votes that were cast are revealed.
    let Position { mut g, source, .. } = position_of(3);
    activate_and_resolve(&mut g, source, SECRET_VOTES);
    vote(&mut g, YOU, YOU);
    vote(&mut g, THEM, YOU);
    g.concede(THIRD);
    next(&mut g);
    assert_eq!(votes(&g), vec![(YOU, YOU), (THEM, YOU)]);
}

/// The position a later voter is asked in says which answers are secret, by whom, and what each could have been; a fork for a
/// search given another of them asks again, plays on and rolls back with that one, and the game keeps the vote that was cast.
#[test]
fn a_search_is_told_which_votes_are_secret_and_can_play_others() {
    let Position { mut g, source, .. } = position_of(3);
    activate_and_resolve(&mut g, source, SECRET_VOTES);
    let secret = |g: &Game| g.state.agenda.last().expect("a run").secret.to_vec();
    assert!(secret(&g).is_empty());
    vote(&mut g, YOU, THEM);
    vote(&mut g, THEM, THEM);
    let known = secret(&g);
    assert_eq!(known.iter().map(|c| (c.at, c.player)).collect::<Vec<_>>(), vec![(0, YOU), (1, THEM)]);
    assert!(known.iter().all(|c| c.possible == [YOU, THEM, THIRD].map(Answer::Player)));

    let mut world = g.fork_for_search();
    world.state.guess_secret_choice(0, &Answer::Player(THIRD));
    world.ask_again();
    let root = world.at;
    vote(&mut world, THIRD, YOU);
    assert_eq!(votes(&world), vec![(YOU, THIRD), (THEM, THEM), (THIRD, YOU)]);
    world.goto(root);
    assert!(chose(&world).is_empty());
    vote(&mut world, THIRD, THIRD);
    assert_eq!(votes(&world), vec![(YOU, THIRD), (THEM, THEM), (THIRD, THIRD)]);

    vote(&mut g, THIRD, YOU);
    assert_eq!(votes(&g), vec![(YOU, THEM), (THEM, THEM), (THIRD, YOU)]);
    assert!(secret(&g).is_empty(), "revealed: no longer secret");
}

/// Numbers chosen in secret and then revealed, any 32-bit number: nothing says one was chosen until the last is, undone and
/// redone too, and then all are told. What a search's world may guess one to be is the same whatever it is, and a world given
/// another plays on with that one.
#[test]
fn numbers_chosen_in_secret_are_revealed_together_and_guessed_without_the_real_one() {
    let numbers = |g: &Game| -> Vec<(PlayerId, u32)> {
        chose(g).into_iter().filter_map(|(by, _, choice, _)| if let ChoiceMade::Number(n) = choice { Some((by, n)) } else { None }).collect()
    };
    let choose = |g: &mut Game, by: PlayerId, n: u32| {
        let r = next(g);
        assert!(matches!(r.kind, RequestKind::ChooseNumber { .. }) && r.player == by);
        g.answer(r.id, by, Answer::Announce(n)).expect("any number");
    };
    let mut guesses = Vec::new();
    for first in [0, 7, u32::MAX] {
        let Position { mut g, source, .. } = position_of(3);
        g.state.update_player(THIRD, |p| p.life = 30);
        activate_and_resolve(&mut g, source, REVEALED_NUMBERS);
        let (start, before) = (g.at, g.log.len());
        choose(&mut g, YOU, first);
        next(&mut g);
        assert_eq!(g.log.len(), before, "nothing says a number was chosen");
        let secret = g.state.agenda.last().expect("a run").secret.to_vec();
        assert_eq!(secret.iter().map(|c| (c.at, c.player)).collect::<Vec<_>>(), [(0, YOU)]);
        guesses.push(secret[0].possible.clone());

        let mut world = g.fork_for_search();
        world.state.guess_secret_choice(0, &Answer::Announce(9));
        world.ask_again();
        choose(&mut world, THEM, 8);
        choose(&mut world, THIRD, 8);
        world.run();
        assert_eq!(numbers(&world), [(YOU, 9), (THEM, 8), (THIRD, 8)]);

        choose(&mut g, THEM, 5);
        let asked = g.at;
        choose(&mut g, THIRD, 6);
        g.run();
        assert_eq!(numbers(&g), [(YOU, first), (THEM, 5), (THIRD, 6)]);
        g.goto(asked);
        assert!(chose(&g).is_empty());
        g.goto(start);
        choose(&mut g, YOU, 1);
        next(&mut g);
        assert!(chose(&g).is_empty());
    }
    assert!(guesses.iter().all(|g| *g == (0..=30).map(Answer::Announce).collect::<Vec<_>>()), "up to the highest life total");
}

/// A choice is a record of what the players know, never an event anything triggers on (CR 101.4b is no game action).
#[test]
fn nothing_triggers_on_a_choice() {
    let event = Event::Chose { player: YOU, source: ObjectId(1), choice: ChoiceMade::Nothing, to: ChosenTo::Choose };
    assert_eq!(EventMask::of(&event), EventMask(0));
    assert_eq!(EventMask::of_history(&event), EventMask::CHOSE);
}
