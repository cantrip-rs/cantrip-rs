//! Soulbond (CR 702.95): `cantrip_mechanics::soulbond`'s two triggered abilities over the core's pairs (`pairing_tests`).
//! No printed soulbond card is built yet, so a test creature with soulbond and Trusted Forcemage's "as long as this
//! creature is paired with another creature, each of those creatures gets +1/+1" stands in for them, and a test artifact's
//! abilities make creatures enter.

use crate::tree::NodeId;
use crate::{Game, Setup};
use cantrip_api::Game as Rules;
use cantrip_api::*;
use cantrip_mechanics::soulbond::{self, SOULBOND};
use cantrip_mechanics::statics::plus_pt;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Soulbond test filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static BEAR: CardDef =
    CardDef { name: "Soulbond test bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
/// Soulbond, and "As long as this creature is paired with another creature, each of those creatures gets +1/+1."
static FORCEMAGE: CardDef = CardDef {
    name: "Soulbond test forcemage",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    abilities: &SOULBOND,
    statics: &[static_ability(
        Layer::PtModify,
        soulbond::each_of_the_pair,
        plus_pt::<1, 1>,
        "As long as this creature is paired with another creature, each of those creatures gets +1/+1.",
    )],
    ..CardDef::BLANK
};

fn tokens(g: &mut dyn Rules, made: &[(&'static CardDef, PlayerId)]) -> Result<(), Suspend> {
    let made: Vec<(CardId, PlayerId)> = made.iter().map(|&(d, p)| (g.card_id(d), p)).collect();
    g.create_tokens_together(&made)?;
    Ok(())
}
fn a_bear(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    tokens(g, &[(&BEAR, item.controller)])
}
fn their_bear(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    let them = g.state().opponents(item.controller).next().expect("an opponent");
    tokens(g, &[(&BEAR, them)])
}
fn a_forcemage(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    tokens(g, &[(&FORCEMAGE, item.controller)])
}
fn two_forcemages(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    tokens(g, &[(&FORCEMAGE, item.controller), (&FORCEMAGE, item.controller)])
}
/// The creature you control that entered last: what the portal's other abilities act on.
fn newest_creature(g: &dyn Query, player: PlayerId) -> ObjectId {
    *g.state().battlefield().iter().rev().find(|&&id| g.controller(id) == player && g.chars(id).is(CardType::Creature)).expect("a creature")
}
fn newest_returns(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    let id = newest_creature(g, item.controller);
    g.return_to_hand(&[id]);
    Ok(())
}
fn newest_stolen(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    let id = newest_creature(g, item.controller);
    let them = g.state().opponents(item.controller).next().expect("an opponent");
    g.gain_control(item.object, id, them, Duration::Indefinite);
    Ok(())
}
fn newest_becomes_an_artifact(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    let id = newest_creature(g, item.controller);
    g.add_effect(item.object, id, EffectKind::SetTypes(TypeSet::of(&[CardType::Artifact])), Duration::EndOfTurn);
    Ok(())
}
/// What makes creatures enter, and leave, change controller or stop being creatures, through the stack as a card's ability
/// does: so their abilities trigger and go on the stack, and resolve, the way they do in a game.
static PORTAL: CardDef = CardDef {
    name: "Soulbond test portal",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(Cost::NONE, a_bear, "{0}: Create a Soulbond test bear token."),
        ability(Cost::NONE, their_bear, "{0}: An opponent creates a Soulbond test bear token."),
        ability(Cost::NONE, a_forcemage, "{0}: Create a Soulbond test forcemage token."),
        ability(Cost::NONE, two_forcemages, "{0}: Create two Soulbond test forcemage tokens."),
        ability(Cost::NONE, newest_returns, "{0}: Return the creature you control that entered last to its owner's hand."),
        ability(Cost::NONE, newest_stolen, "{0}: An opponent gains control of the creature you control that entered last."),
        ability(Cost::NONE, newest_becomes_an_artifact, "{0}: The creature you control that entered last becomes an artifact until end of turn."),
    ],
    ..CardDef::BLANK
};
const BEAR_ENTERS: u8 = 0;
const THEIR_BEAR_ENTERS: u8 = 1;
const FORCEMAGE_ENTERS: u8 = 2;
const TWO_FORCEMAGES_ENTER: u8 = 3;
/// The portal's abilities that end what CR 702.95e names, on the creature you control that entered last: it leaves the
/// battlefield, another player gains control of it, it stops being a creature.
const BREAKS: [u8; 3] = [4, 5, 6];

/// A game in your first main phase, nothing on the stack, with the portal.
fn game() -> (Game, ObjectId) {
    let table = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &FORCEMAGE, &PORTAL])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut game = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    game.verify = true;
    let portal = game.state.push_obj(Obj::new(table.id_of(&PORTAL), YOU, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, portal);
    until(&mut game, main_phase);
    (game, portal)
}

fn main_phase(game: &Game, request: &Request) -> bool {
    request.player == YOU
        && matches!(request.kind, RequestKind::Priority { .. })
        && game.state.stack.is_empty()
        && game.state.turn.active == YOU
        && game.state.turn.step() == Step::PrecombatMain
}

/// The creatures the portal's `ability` makes enter, once it has resolved: what they trigger is still to go on the stack.
fn enter(game: &mut Game, portal: ObjectId, ability: u8) -> Vec<ObjectId> {
    until(game, main_phase);
    let before = game.state.battlefield().to_vec();
    activate(game, portal, ability);
    game.state.battlefield().iter().copied().filter(|id| !before.contains(id)).collect()
}

/// Activates the portal's `ability` at the next priority you get - in response to what is on the stack, if anything is - and
/// plays on until it has resolved.
fn activate(game: &mut Game, portal: ObjectId, ability: u8) {
    let request = until(game, |_, request| request.player == YOU && matches!(request.kind, RequestKind::Priority { .. }));
    let RequestKind::Priority { options, .. } = &request.kind else { unreachable!() };
    let option = options
        .iter()
        .find(|o| o.source == Some(portal) && o.kind == ActionKind::ActivateAbility && o.index == ability)
        .expect("the portal's ability");
    game.answer(request.id, YOU, Answer::Act(Action::of(option))).unwrap();
    until(game, |game, _| !game.state.stack.iter().any(|i| i.object == portal));
}

/// Plays on, answering the plain way - passes, triggers in the order given - until `stop` holds of a question.
fn until(game: &mut Game, stop: impl Fn(&Game, &Request) -> bool) -> Request {
    for _ in 0..400 {
        game.run();
        let request = game.pending().cloned().expect("a question");
        if stop(game, &request) {
            return request;
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::OrderTriggers { sources, .. } => Answer::Order((0..sources.len() as u32).collect()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            RequestKind::DeclareAttackers { .. } => Answer::Attack(Vec::new()),
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            other => panic!("unexpected question {other:?}"),
        };
        game.answer(request.id, request.player, answer).unwrap();
    }
    panic!("question not reached");
}

/// The next pairing question, or none if the game came back to your main phase with an empty stack first.
fn next_pairing(game: &mut Game) -> Option<Request> {
    let request = until(game, |game, request| main_phase(game, request) || is_pairing(request));
    is_pairing(&request).then_some(request)
}

fn is_pairing(request: &Request) -> bool {
    matches!(request.kind, RequestKind::ChooseCards { purpose: Purpose::Pair, .. })
}

/// What a pairing question offers: its source (the creature with soulbond) and its creatures.
fn offered(request: &Request) -> (ObjectId, Vec<ObjectId>) {
    match &request.kind {
        RequestKind::ChooseCards { source, cards, rule, .. } => {
            assert_eq!(rule.count, Count::UpTo(1), "you may pair with one creature, or none");
            (*source, cards.clone())
        }
        _ => unreachable!(),
    }
}

fn choose(game: &mut Game, request: &Request, chosen: Option<ObjectId>) {
    game.answer(request.id, request.player, Answer::Cards(chosen.into_iter().collect())).unwrap();
}

fn pt(game: &Game, id: ObjectId) -> (Option<i32>, Option<i32>) {
    let c = game.chars(id);
    (c.power, c.toughness)
}

#[test]
fn a_creature_with_soulbond_entering_may_pair_with_another_unpaired_creature_you_control() {
    let (mut game, portal) = game();
    let first = enter(&mut game, portal, BEAR_ENTERS)[0];
    let second = enter(&mut game, portal, BEAR_ENTERS)[0];
    let theirs = enter(&mut game, portal, THEIR_BEAR_ENTERS)[0];
    let mage = enter(&mut game, portal, FORCEMAGE_ENTERS)[0];
    let request = next_pairing(&mut game).expect("asked");
    assert_eq!(request.player, YOU);
    let (source, cards) = offered(&request);
    assert_eq!(source, mage, "the creature with soulbond asks");
    assert_eq!(cards, vec![first, second], "your other unpaired creatures, not another player's");
    assert!(!cards.contains(&theirs));
    choose(&mut game, &request, Some(second));
    assert_eq!(game.paired_with(mage), Some(second));
    assert_eq!(game.paired_with(second), Some(mage));
    assert_eq!(game.paired_with(first), None);
    assert!(next_pairing(&mut game).is_none());
}

#[test]
fn another_creature_entering_under_your_control_may_pair_with_it() {
    let (mut game, portal) = game();
    let mage = enter(&mut game, portal, FORCEMAGE_ENTERS)[0];
    assert!(next_pairing(&mut game).is_none(), "no other creature: the first ability does not trigger");
    let theirs = enter(&mut game, portal, THEIR_BEAR_ENTERS)[0];
    assert!(next_pairing(&mut game).is_none(), "another player's creature entering: nothing");
    let bear = enter(&mut game, portal, BEAR_ENTERS)[0];
    let request = next_pairing(&mut game).expect("asked");
    assert_eq!(offered(&request), (mage, vec![bear]), "that creature, with this one");
    choose(&mut game, &request, Some(bear));
    assert_eq!(game.paired_with(bear), Some(mage));
    assert_eq!(game.paired_with(theirs), None);
}

#[test]
fn declining_pairs_nothing() {
    let (mut game, portal) = game();
    let bear = enter(&mut game, portal, BEAR_ENTERS)[0];
    let mage = enter(&mut game, portal, FORCEMAGE_ENTERS)[0];
    let request = next_pairing(&mut game).expect("asked");
    choose(&mut game, &request, None);
    assert_eq!((game.paired_with(mage), game.paired_with(bear)), (None, None));
    assert_eq!(pt(&game, mage), (Some(2), Some(2)));
    // Unpaired, it may still be paired with the next creature to enter.
    let other = enter(&mut game, portal, BEAR_ENTERS)[0];
    let request = next_pairing(&mut game).expect("asked again");
    choose(&mut game, &request, Some(other));
    assert_eq!(game.paired_with(mage), Some(other));
}

#[test]
fn a_paired_creature_is_no_part_of_another_pairing() {
    let (mut game, portal) = game();
    let bear = enter(&mut game, portal, BEAR_ENTERS)[0];
    let mage = enter(&mut game, portal, FORCEMAGE_ENTERS)[0];
    let request = next_pairing(&mut game).unwrap();
    choose(&mut game, &request, Some(bear));
    // A third creature entering: this one is paired, so the second ability does not trigger (CR 603.4, 702.95d).
    let third = enter(&mut game, portal, BEAR_ENTERS)[0];
    assert!(next_pairing(&mut game).is_none());
    // A second soulbond creature entering: the only other unpaired creature is the third, not either of the pair.
    let second = enter(&mut game, portal, FORCEMAGE_ENTERS)[0];
    let request = next_pairing(&mut game).expect("asked");
    assert_eq!(offered(&request), (second, vec![third]), "both must be unpaired");
    choose(&mut game, &request, None);
    assert!(next_pairing(&mut game).is_none(), "the first's second ability: it is paired, so it did not trigger");
    assert_eq!(game.paired_with(mage), Some(bear));
}

#[test]
fn no_pair_if_that_creature_left_changed_controller_or_stopped_being_a_creature_before_it_resolves() {
    for case in 0..3 {
        let (mut game, portal) = game();
        let mage = enter(&mut game, portal, FORCEMAGE_ENTERS)[0];
        enter(&mut game, portal, BEAR_ENTERS);
        // In response to the pairing ability, the bear leaves, is stolen, or stops being a creature.
        activate(&mut game, portal, BREAKS[case]);
        assert!(!game.state.stack.is_empty(), "case {case}: the pairing ability is still to resolve");
        assert!(next_pairing(&mut game).is_none(), "case {case}: nothing to pair, nothing asked (CR 702.95c, 603.4)");
        assert_eq!(game.paired_with(mage), None, "case {case}");
        assert!(game.state.pairs.is_empty());
    }
}

#[test]
fn no_pair_if_the_soulbond_creature_left_changed_controller_or_stopped_being_a_creature_before_it_resolves() {
    for case in 0..3 {
        let (mut game, portal) = game();
        let bear = enter(&mut game, portal, BEAR_ENTERS)[0];
        enter(&mut game, portal, FORCEMAGE_ENTERS);
        // In response to its pairing ability, the soulbond creature leaves, is stolen, or stops being a creature.
        activate(&mut game, portal, BREAKS[case]);
        assert!(!game.state.stack.is_empty(), "case {case}: the pairing ability is still to resolve");
        assert!(next_pairing(&mut game).is_none(), "case {case}: it can't be paired (CR 702.95c, 603.4)");
        assert_eq!(game.paired_with(bear), None, "case {case}");
        assert!(game.state.pairs.is_empty());
    }
}

#[test]
fn two_soulbond_creatures_entering_together_pair_once() {
    let (mut game, portal) = game();
    let bear = enter(&mut game, portal, BEAR_ENTERS)[0];
    let mages = enter(&mut game, portal, TWO_FORCEMAGES_ENTER);
    assert_eq!(mages.len(), 2);
    // Four abilities triggered: each one's own entering, and each the other's (CR 603.2). The first to resolve pairs; as
    // each of the others resolves, its intervening "if" no longer holds (CR 603.4).
    let request = next_pairing(&mut game).expect("asked");
    let (source, cards) = offered(&request);
    assert!(mages.contains(&source));
    let other = if source == mages[0] { mages[1] } else { mages[0] };
    assert!(cards.contains(&other), "the soulbond creature that entered with it is another creature you control");
    choose(&mut game, &request, Some(other));
    assert_eq!(game.paired_with(source), Some(other));
    assert!(next_pairing(&mut game).is_none(), "nothing else is asked");
    assert_eq!(game.paired_with(bear), None);
    // Each soulbond creature's ability gives each of the pair +1/+1.
    assert_eq!(pt(&game, mages[0]), (Some(4), Some(4)));
    assert_eq!(pt(&game, mages[1]), (Some(4), Some(4)));
    assert_eq!(pt(&game, bear), (Some(2), Some(2)));
}

#[test]
fn each_of_the_pair_gets_the_bonus_until_the_pair_breaks() {
    for case in 0..3 {
        let (mut game, portal) = game();
        let outsider = enter(&mut game, portal, BEAR_ENTERS)[0];
        let mage = enter(&mut game, portal, FORCEMAGE_ENTERS)[0];
        let request = next_pairing(&mut game).unwrap();
        choose(&mut game, &request, None);
        let bear = enter(&mut game, portal, BEAR_ENTERS)[0];
        let request = next_pairing(&mut game).unwrap();
        choose(&mut game, &request, Some(bear));
        assert_eq!(pt(&game, mage), (Some(3), Some(3)));
        assert_eq!(pt(&game, bear), (Some(3), Some(3)), "each of those creatures (CR 702.95b)");
        assert_eq!(pt(&game, outsider), (Some(2), Some(2)), "not a creature outside the pair");
        // The bear leaves the battlefield, another player gains control of it, or it stops being a creature.
        activate(&mut game, portal, BREAKS[case]);
        assert_eq!(game.paired_with(mage), None, "case {case}: broken at once (CR 702.95e)");
        assert_eq!(game.paired_with(bear), None, "case {case}: both unpaired");
        assert_eq!(pt(&game, mage), (Some(2), Some(2)), "case {case}: and the bonus with it");
        if case == 1 {
            assert_eq!(game.state.obj(bear).controller, THEM);
            assert_eq!(pt(&game, bear), (Some(2), Some(2)));
        }
        // Unpaired again, the soulbond creature may be paired with the next creature to enter.
        let next = enter(&mut game, portal, BEAR_ENTERS)[0];
        let request = next_pairing(&mut game).unwrap_or_else(|| panic!("case {case}: asked again"));
        choose(&mut game, &request, Some(next));
        assert_eq!(game.paired_with(mage), Some(next));
        assert_eq!(pt(&game, next), (Some(3), Some(3)));
    }
}

#[test]
fn a_pairing_undoes_and_redoes_through_the_game_log_tree() {
    let (mut game, portal) = game();
    let bear = enter(&mut game, portal, BEAR_ENTERS)[0];
    let mage = enter(&mut game, portal, FORCEMAGE_ENTERS)[0];
    let request = next_pairing(&mut game).unwrap();
    let before: NodeId = game.checkpoint();
    choose(&mut game, &request, Some(bear));
    assert!(next_pairing(&mut game).is_none());
    let paired = game.checkpoint();
    let paired_state = game.state.clone();
    assert_eq!(game.paired_with(mage), Some(bear));
    game.goto(before);
    assert_eq!(game.paired_with(mage), None, "undone");
    assert!(game.state.pairs.is_empty());
    choose(&mut game, &request, None);
    assert!(next_pairing(&mut game).is_none());
    let declined = game.checkpoint();
    assert_eq!((game.paired_with(mage), pt(&game, bear)), (None, (Some(2), Some(2))));
    game.goto(paired);
    assert!(game.state == paired_state, "redone exactly");
    assert_eq!(game.paired_with(bear), Some(mage));
    assert_eq!(pt(&game, bear), (Some(3), Some(3)));
    game.goto(declined);
    assert_eq!(game.paired_with(mage), None, "across the common ancestor");
}

/// "Except it loses soulbond" (CR 707.9b): the copy has neither of soulbond's abilities, keeps the rest of the text, and a
/// copy of it is without them too.
#[test]
fn a_copy_that_loses_soulbond_has_the_rest_of_the_text() {
    let (mut game, _) = game();
    let values = Copiable::of(game.cards.id_of(&FORCEMAGE));
    let mut made = Vec::new();
    for copy in [values, values.without_soulbond()] {
        let id = game.state.push_obj(Obj::new(copy.card, YOU, Zone::BATTLEFIELD));
        game.state.update_obj(id, |o| { o.token = true; o.copy = Some(copy); });
        game.state.zone_push(Zone::BATTLEFIELD, id);
        made.push(id);
    }
    let abilities = |id| game.chars(id).abilities.iter().flatten().count();
    assert_eq!((abilities(made[0]), abilities(made[1])), (2, 0));
    assert_eq!(game.chars(made[1]).name, FORCEMAGE.name);
    assert!(game.copiable_values(made[1]).has_no_soulbond() && !game.copiable_values(made[0]).has_no_soulbond());
}
