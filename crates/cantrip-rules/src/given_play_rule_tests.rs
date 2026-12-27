//! A play rule an effect gives a permanent (`AbilityDef::PlayRule`, CR 613.1f) has, as a continuous effect, the later of the
//! permanent's timestamp and that of the effect that gave it (CR 613.7a): a given "You have no maximum hand size" (Nerd
//! Rage's kind) is judged against the other maximum-hand-size effects in that order (CR 613.11, 613.7). Over test cards.

use crate::permissions::maximum_hand_size;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);

/// A creature that lists "You have no maximum hand size" to give itself.
static HOLDER: CardDef = CardDef {
    name: "Given Play Rule Test Holder",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    delayed: &[granted_play_rule(PlayRule::MaximumHandSize(None), "You have no maximum hand size.")],
    ..CardDef::BLANK
};

/// "Other creatures you control have 'You have no maximum hand size'", a static ability that gives its card's listed rule.
fn others_you_control(q: &dyn LayerQuery, source: ObjectId, object: ObjectId, chars: &Chars) -> bool {
    object != source && chars.is(CardType::Creature) && q.state().obj(object).controller == q.state().obj(source).controller
}

fn give_no_maximum(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let given = AbilityRef::delayed(q.state().obj(source).card, 0);
    if let Some(slot) = chars.abilities.iter().position(|a| a.is_none()) {
        chars.abilities[slot] = Some(given);
    }
}

static GIVER: CardDef = CardDef {
    name: "Given Play Rule Test Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, others_you_control, give_no_maximum, "Other creatures you control have \"You have no maximum hand size.\"")],
    delayed: &[granted_play_rule(PlayRule::MaximumHandSize(None), "You have no maximum hand size.")],
    ..CardDef::BLANK
};

/// A plain creature to be given the rule.
static BEAR: CardDef = CardDef { name: "Given Play Rule Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

/// A card `YOU` own and control on the battlefield, entered now.
fn enter(game: &mut Game, def: &'static CardDef) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), YOU, Zone::BATTLEFIELD));
    let entered = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = entered);
    game.state.zone_push(Zone::BATTLEFIELD, id);
    // A permanent with a static ability entered, as the engine marks it.
    if !def.statics.is_empty() {
        game.state.see_statics();
    }
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&HOLDER, &GIVER, &BEAR])));
    Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

/// An effect of `holder`'s, made now, about `affected`.
fn effect(game: &mut Game, holder: ObjectId, affected: ObjectId, kind: EffectKind) {
    let timestamp = game.state.timestamp();
    game.state.effect_push(ContinuousEffect { source: holder, controller: YOU, timestamp, affected, kind, duration: Duration::Indefinite, words: Words::NONE });
}

/// The holder on the battlefield, entered first; then "your maximum hand size is five" from a resolved spell; then the holder
/// given "You have no maximum hand size". The given rule's timestamp is the grant's, later than the five's, so you have no
/// maximum - read at the holder's own timestamp it would be the oldest, and the five would win. A maximum of four made after
/// the grant is newer still, and wins.
#[test]
fn a_given_maximum_hand_size_has_the_timestamp_of_the_effect_that_gave_it() {
    let mut game = game();
    let table = game.cards;
    let holder = enter(&mut game, &HOLDER);
    assert_eq!(maximum_hand_size(&cx(&mut game), YOU), Some(7), "nothing given yet");

    effect(&mut game, holder, holder, EffectKind::MaximumHandSize(Some(5)));
    assert_eq!(maximum_hand_size(&cx(&mut game), YOU), Some(5));

    effect(&mut game, holder, holder, EffectKind::AddAbility(AbilityRef::delayed(table.id_of(&HOLDER), 0)));
    assert_eq!(maximum_hand_size(&cx(&mut game), YOU), None, "the given rule is as new as its grant, newer than the five (CR 613.7a)");

    effect(&mut game, holder, holder, EffectKind::MaximumHandSize(Some(4)));
    assert_eq!(maximum_hand_size(&cx(&mut game), YOU), Some(4), "a maximum made after the grant is newer");
}

/// The same order with a static ability as the giver: the creature enters, then "your maximum hand size is five", then the
/// permanent whose static ability gives the creature "You have no maximum hand size". The given rule's timestamp is the
/// giver's (CR 613.7a), so you have no maximum. A new one the giver is given (CR 613.7e-g) is the rule's too, though the ability is
/// the one it gave before (`Obj::granting`).
#[test]
fn a_maximum_hand_size_a_static_ability_gives_has_its_givers_timestamp() {
    let mut game = game();
    let bear = enter(&mut game, &BEAR);
    effect(&mut game, bear, bear, EffectKind::MaximumHandSize(Some(5)));
    assert_eq!(maximum_hand_size(&cx(&mut game), YOU), Some(5));
    let giver = enter(&mut game, &GIVER);
    assert_eq!(maximum_hand_size(&cx(&mut game), YOU), None, "the given rule is as new as its giver, newer than the five (CR 613.7a)");
    effect(&mut game, bear, bear, EffectKind::MaximumHandSize(Some(4)));
    assert_eq!(maximum_hand_size(&cx(&mut game), YOU), Some(4), "a maximum made after the giver entered is newer");
    game.state.give_new_timestamp(giver);
    assert_eq!(maximum_hand_size(&cx(&mut game), YOU), None, "the giver's new timestamp is newer still");
}

const THEM: PlayerId = PlayerId(1);
fn opponent(_: &dyn Query, a: &Asker, p: PlayerId) -> bool {
    p != a.controller
}
fn anyone(_: &dyn Query, _: &Asker, _: PlayerId) -> bool {
    true
}
/// Cursed Rack's kind: a rule about the maximum hand size of players other than its controller.
static RACK: CardDef = CardDef {
    name: "Cursed Rack hand-size fixture",
    types: TypeSet::of(&[CardType::Artifact]),
    play_rules: &[PlayRule::MaximumHandSizeOf(opponent, |_, _| Some(4))],
    ..CardDef::BLANK
};
static UNLIMITED: CardDef = CardDef { name: "Hand-size unlimited fixture", play_rules: &[PlayRule::MaximumHandSizeOf(anyone, |_, _| None)], ..RACK };
/// Reliquary Tower's kind: "You have no maximum hand size."
static TOWER: CardDef = CardDef { name: "Hand-size tower fixture", play_rules: &[PlayRule::MaximumHandSize(None)], ..RACK };
/// Trusted Advisor's kind: "Your maximum hand size is increased by two."
static ADVISOR: CardDef = CardDef { name: "Hand-size advisor fixture", play_rules: &[PlayRule::MaximumHandSizeIncreased(2)], ..RACK };
fn you(_: &dyn Query, a: &Asker, p: PlayerId) -> bool {
    p == a.controller
}
/// Thought Devourer's kind: "Your maximum hand size is reduced by four."
static DEVOURER: CardDef = CardDef { name: "Hand-size devourer fixture", play_rules: &[PlayRule::MaximumHandSizeReducedOf(you, 4)], ..RACK };
/// Gnat Miser's kind: "Each opponent's maximum hand size is reduced by one."
static MISER: CardDef = CardDef { name: "Hand-size miser fixture", play_rules: &[PlayRule::MaximumHandSizeReducedOf(opponent, 1)], ..RACK };
/// Lists Thought Devourer's rule to give itself.
static BORROWER: CardDef = CardDef {
    name: "Hand-size borrower fixture",
    play_rules: &[],
    delayed: &[granted_play_rule(PlayRule::MaximumHandSizeReducedOf(you, 4), "Your maximum hand size is reduced by four.")],
    ..RACK
};
fn hand_game() -> Game {
    let cards = Box::leak(Box::new(CardTable::new([&RACK, &UNLIMITED, &TOWER, &ADVISOR, &DEVOURER, &MISER, &BORROWER, &BEAR])));
    Game::new(cards, &Setup { decks: vec![vec![]; 3], ..Default::default() })
}
#[test]
fn a_static_hand_size_limit_follows_its_controller_and_stops_with_ability_loss() {
    use cantrip_api::Game as Rules;
    let mut g = hand_game();
    let rack = enter(&mut g, &RACK);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(7));
    for player in [THEM, PlayerId(2)] {
        assert_eq!(maximum_hand_size(&cx(&mut g), player), Some(4));
    }
    g.state.update_obj(rack, |o| o.controller = THEM);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(4));
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(7));
    cx(&mut g).add_effect(rack, rack, EffectKind::LoseAllAbilities, Duration::Indefinite);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(7));
}
/// The newest of a player's maximum-hand-size effects decides, whoever controls its source and whichever way it reads (CR
/// 613.11, 613.7): an opponent's four, then anyone's none, then a resolved spell's six, then a second four.
#[test]
fn a_named_players_hand_size_takes_its_place_in_timestamp_order() {
    let mut g = hand_game();
    let rack = enter(&mut g, &RACK);
    enter(&mut g, &UNLIMITED);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), None);
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect { source: rack, controller: THEM, affected: rack, timestamp, kind: EffectKind::MaximumHandSize(Some(6)), duration: Duration::Indefinite, words: Words::NONE });
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(6));
    enter(&mut g, &RACK);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(4));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), None, "the unlimited rule names its controller too");
}
#[test]
fn a_copied_static_hand_size_limit_applies_at_the_sources_timestamp() {
    use cantrip_api::Game as Rules;
    let mut g = hand_game();
    let bear = enter(&mut g, &BEAR);
    let card = g.cards.id_of(&RACK);
    cx(&mut g).set_copy(bear, Copiable::of(card));
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(4));
}
/// "You have no maximum hand size" is its controller's alone: an opponent's Reliquary Tower leaves your seven, while a rule
/// that names its players (Cursed Rack's kind) is judged for every player whoever controls it.
#[test]
fn your_maximum_hand_size_is_of_its_controller_alone() {
    let mut g = hand_game();
    let tower = enter(&mut g, &TOWER);
    g.state.update_obj(tower, |o| o.controller = THEM);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), None);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(7), "an opponent's \"you\" is not you");
}
/// An increase adds to what the effects before it left, and one that sets the maximum later replaces the increased one
/// (CR 613.11, 613.7).
#[test]
fn an_increased_hand_size_applies_in_timestamp_order() {
    let mut g = hand_game();
    let first = enter(&mut g, &ADVISOR);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(9));
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(7), "an opponent's \"your\" is not you");
    let second = enter(&mut g, &ADVISOR);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(11));
    for advisor in [first, second] {
        g.state.update_obj(advisor, |o| o.controller = THEM);
    }
    enter(&mut g, &RACK);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(4), "the newer rack sets it");
    let third = enter(&mut g, &ADVISOR);
    g.state.update_obj(third, |o| o.controller = THEM);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(6), "the newest advisor adds to the four");
}
/// "No maximum hand size" stays none, whichever came first: there is nothing to increase.
#[test]
fn an_increase_gives_no_maximum_to_a_player_without_one() {
    let mut g = hand_game();
    enter(&mut g, &ADVISOR);
    enter(&mut g, &TOWER);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), None);
    enter(&mut g, &ADVISOR);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), None);
}
/// A reduction is taken from what the effects before it left (CR 613.11, 613.7), as the rulings of Thought Devourer and Gnat
/// Miser say with Cursed Rack.
#[test]
fn a_reduced_hand_size_applies_in_timestamp_order() {
    let mut g = hand_game();
    let devourer = enter(&mut g, &DEVOURER);
    g.state.update_obj(devourer, |o| o.controller = THEM);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(3));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(7), "an opponent's \"your\" is not you");
    enter(&mut g, &RACK);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(4), "the newer rack sets it");
    enter(&mut g, &MISER);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(3), "the miser takes one from the four");
    g.state.give_new_timestamp(devourer);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(0), "one from the four, then four from the three: never less than none");
}
/// "Each opponent's" is each player but the controller, and reductions of one player add up.
#[test]
fn each_opponents_hand_size_is_reduced_by_every_miser() {
    let mut g = hand_game();
    enter(&mut g, &MISER);
    let second = enter(&mut g, &MISER);
    let sizes = |g: &mut Game| [YOU, THEM, PlayerId(2)].map(|p| maximum_hand_size(&cx(g), p));
    assert_eq!(sizes(&mut g), [Some(7), Some(5), Some(5)]);
    g.state.update_obj(second, |o| o.controller = THEM);
    assert_eq!(sizes(&mut g), [Some(6), Some(6), Some(5)]);
}
/// No maximum stays none, whichever came first.
#[test]
fn a_reduction_gives_no_maximum_to_a_player_without_one() {
    let mut g = hand_game();
    enter(&mut g, &DEVOURER);
    enter(&mut g, &TOWER);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), None);
    enter(&mut g, &DEVOURER);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), None);
}
/// Only what they all come to is never below zero (CR 107.1b): three devourers take five more than the seven, and two
/// advisors after them make up four of those, so the maximum is still zero until a third.
#[test]
fn an_increase_first_makes_up_what_reductions_took_beyond_zero() {
    let mut g = hand_game();
    for _ in 0..3 {
        enter(&mut g, &DEVOURER);
    }
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(0));
    for expected in [0, 0, 1] {
        enter(&mut g, &ADVISOR);
        assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(expected));
    }
}
/// A reduction an effect gives a permanent applies at the timestamp of that effect (CR 613.7a), later than the rack the
/// permanent came before.
#[test]
fn a_given_reduction_has_the_timestamp_of_the_effect_that_gave_it() {
    let mut g = hand_game();
    let table = g.cards;
    let borrower = enter(&mut g, &BORROWER);
    let rack = enter(&mut g, &RACK);
    g.state.update_obj(rack, |o| o.controller = THEM);
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(4));
    effect(&mut g, borrower, borrower, EffectKind::AddAbility(AbilityRef::delayed(table.id_of(&BORROWER), 0)));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(0));
}
/// Seven minus the permanents the rule's controller controls: a maximum that varies (Winter, Misanthropic Guide's kind).
fn seven_minus_your_permanents(q: &dyn Query, a: &Asker) -> Option<u32> {
    let yours = q.state().battlefield().iter().filter(|&&o| q.state().obj(o).controller == a.controller).count();
    Some(7u32.saturating_sub(yours as u32))
}
static SHRINKING: CardDef = CardDef { name: "Hand-size shrinking fixture", play_rules: &[PlayRule::MaximumHandSizeOf(opponent, seven_minus_your_permanents)], ..RACK };
/// The maximum is asked each time the rule is judged, so it follows the game: one permanent, six; two, five.
#[test]
fn a_named_players_hand_size_may_vary_with_the_game() {
    let cards = Box::leak(Box::new(CardTable::new([&SHRINKING, &BEAR])));
    let mut g = Game::new(cards, &Setup { decks: vec![vec![]; 2], ..Default::default() });
    enter(&mut g, &SHRINKING);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(6));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(7));
    enter(&mut g, &BEAR);
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(5));
}

/// Inspired Idea's kind, "Your maximum hand size is reduced by three" from a resolved spell (CR 402.2, 611.2a): each such effect
/// takes its own three, a rule that sets the maximum after them replaces what they left, and one made later takes from that (CR
/// 613.11, 613.7). It is its controller's alone, and it never leaves less than nothing.
#[test]
fn resolved_hand_size_reductions_add_up_in_timestamp_order() {
    let mut g = hand_game();
    let source = enter(&mut g, &BEAR);
    effect(&mut g, source, source, EffectKind::MaximumHandSizeReduced(3));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(4));
    assert_eq!(maximum_hand_size(&cx(&mut g), THEM), Some(7), "its controller's alone");
    effect(&mut g, source, source, EffectKind::MaximumHandSizeReduced(3));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(1), "two add up");
    effect(&mut g, source, source, EffectKind::MaximumHandSizeReduced(3));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(0), "no less than nothing");
    effect(&mut g, source, source, EffectKind::MaximumHandSize(Some(5)));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(5), "a later one sets it");
    effect(&mut g, source, source, EffectKind::MaximumHandSizeReduced(3));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), Some(2), "and a later one still takes from that");
    enter(&mut g, &TOWER);
    effect(&mut g, source, source, EffectKind::MaximumHandSizeReduced(3));
    assert_eq!(maximum_hand_size(&cx(&mut g), YOU), None, "no maximum less three is no maximum");
}
