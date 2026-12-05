//! "Can't cast spells from anywhere other than their hands" (Drannith Magistrate's static ability, Avatar's Wrath's effect
//! until its caster's next turn) is about the player's own hand: a card in a hand is in its owner's hand (CR 109.5, 400.3),
//! so a spell a player casts from another player's hand (Sen Triplets, Silent-Blade Oni) is cast from somewhere other than
//! their hand, and is barred (CR 101.2). No implemented card lets a player cast from another player's hand, so the probes
//! here do: as each resolves, it asks whether a player could cast the one "Whose Instant" in the game from where it is
//! (the offer: `could_cast_during_resolution_by`, `cast_ways_during_resolution_by`), and has them cast it
//! (`cast_during_resolution_as`); the two must agree. The probes are not card implementations; the restrictions are the
//! printed cards'.
//!
//! Memory Vessel's "they can't play cards from their hand" is the same question of playing, casting and land plays alike
//! (CR 305.1): each player is barred from their own hand, and not from another player's. A land probe asks it of the one
//! "Whose Land" in a hand (`land_ways_during_resolution_by`, `play_land_during_resolution_by`).

use std::sync::OnceLock;

use cantrip_api::*;
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing_happens(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// The card the probes have cast: a {0} instant with no targets.
static WHOSE: CardDef = CardDef {
    name: "Whose Instant",
    oracle: true,
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Instant]),
    spell: Some(SpellDef { targets: &[], effect: nothing_happens }),
    ..CardDef::BLANK
};

/// What a probe recorded, as life its controller gained: whether the player could cast the card (1), whether it had a way
/// to be cast (2), and whether the cast was made (4).
const COULD: i32 = 1;
const WAYS: i32 = 2;
const CAST: i32 = 4;

fn whose_instant(g: &dyn cantrip_api::Game) -> ObjectId {
    whose(g, "Whose Instant")
}

/// The one card named `name` in a hand or a graveyard.
fn whose(g: &dyn cantrip_api::Game, name: &str) -> ObjectId {
    let s = g.state();
    [Zone::hand(ME), Zone::hand(THEM), Zone::graveyard(ME), Zone::graveyard(THEM)]
        .into_iter()
        .flat_map(|zone| s.zone(zone).iter().copied())
        .find(|&id| g.card(s.obj(id).card).name == name)
        .expect("the card is in a hand or a graveyard")
}

/// The land the land probe has played: a land with no abilities.
static WHOSE_LAND: CardDef = CardDef { name: "Whose Land", oracle: true, has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// "You may play Whose Land from where it is": judged for the probe's controller, then played by them.
fn i_play_it(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let card = whose(g, "Whose Land");
    let ways = g.land_ways_during_resolution_by(card, item.controller).contains(&0);
    g.gain_life(item.controller, if ways { COULD + WAYS } else { 0 });
    if g.play_land_during_resolution_by(card, item.controller, 0)?.is_some() {
        g.gain_life(item.controller, CAST);
    }
    Ok(())
}

/// "`caster` may cast Whose Instant from where it is": judged for them, then cast by them.
fn probe(g: &mut dyn cantrip_api::Game, item: &StackItem, caster: PlayerId) -> Result<(), Suspend> {
    let card = whose_instant(g);
    let could = g.could_cast_during_resolution_by(card, caster);
    let ways = !g.cast_ways_during_resolution_by(card, caster).is_empty();
    g.gain_life(item.controller, if could { COULD } else { 0 } + if ways { WAYS } else { 0 });
    if g.cast_during_resolution_as(card, CastTerms { caster: Some(caster), ..CastTerms::default() })? {
        g.gain_life(item.controller, CAST);
    }
    Ok(())
}

fn i_cast_it(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    probe(g, item, item.controller)
}

fn they_cast_it(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let them = g.state().opponents(item.controller).next().unwrap();
    probe(g, item, them)
}

static I_CAST: CardDef = CardDef {
    name: "Probe I Cast",
    oracle: true,
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Instant]),
    spell: Some(SpellDef { targets: &[], effect: i_cast_it }),
    ..CardDef::BLANK
};

static THEY_CAST: CardDef = CardDef { name: "Probe They Cast", spell: Some(SpellDef { targets: &[], effect: they_cast_it }), ..I_CAST };

static I_PLAY: CardDef = CardDef { name: "Probe I Play", spell: Some(SpellDef { targets: &[], effect: i_play_it }), ..I_CAST };

static FILLER: CardDef = CardDef { name: "Whose Filler", has_cost: false, ..CardDef::BLANK };

fn printed(name: &str) -> &'static CardDef {
    cantrip_cards::all().into_iter().find(|c| c.name == name).unwrap()
}

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        CardTable::new([
            &WHOSE,
            &WHOSE_LAND,
            &I_CAST,
            &THEY_CAST,
            &I_PLAY,
            &FILLER,
            printed("Drannith Magistrate"),
            printed("Avatar's Wrath"),
            printed("Plains"),
            printed("Memory Vessel"),
        ])
    })
}

/// A game in my precombat main phase of turn 1 with priority, both hands empty and seventeen cards in each library.
fn game() -> RulesGame {
    let cards = table();
    let filler = cards.find("Whose Filler").unwrap();
    let mut game = RulesGame::new(cards, &Setup { decks: vec![vec![filler; 17], vec![filler; 17]], seed: 1, ..Setup::default() });
    for player in [ME, THEM] {
        for id in game.state.zone(Zone::hand(player)).to_vec() {
            assert!(game.state.zone_remove(Zone::hand(player), id));
            game.state.update_obj(id, |o| o.zone = Zone::library(player));
            game.state.zone_push(Zone::library(player), id);
        }
    }
    game.state.update_turn(|t| {
        t.number = 1;
        t.active = ME;
        t.priority = ME;
        t.set_step(Step::PrecombatMain);
        t.began = true;
    });
    game.state.frame_push(Frame::new(FrameKind::Priority));
    game
}

/// A card named `name` owned by `owner`, put into `zone`.
fn put(game: &mut RulesGame, name: &str, owner: PlayerId, zone: Zone) -> ObjectId {
    let card = game.cards.find(name).unwrap();
    let id = game.state.push_obj(Obj::new(card, owner, zone));
    game.state.zone_push(zone, id);
    id
}

/// Answers the questions of a cast or a resolution until there is priority again with `until` true: targets with none,
/// payments with mana from the pool, then a confirmation, or else a land's mana ability; priority is passed.
fn answer_until(game: &mut RulesGame, until: impl Fn(&RulesGame, &Request) -> bool) -> Request {
    for _ in 0..256 {
        game.run();
        let request = game.pending().cloned().expect("a question");
        let answer = match &request.kind {
            RequestKind::Priority { .. } if until(game, &request) => return request,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::ChooseTarget { .. } => Answer::Targets(vec![]),
            RequestKind::PayCosts { options, .. } => {
                let pay = options
                    .iter()
                    .find(|o| o.kind == ActionKind::AssignMana)
                    .or_else(|| options.iter().find(|o| o.kind == ActionKind::ConfirmCasting))
                    .or_else(|| options.iter().find(|o| o.kind == ActionKind::ActivateAbility))
                    .unwrap_or_else(|| panic!("unexpected payment options: {options:?}"));
                Answer::Act(Action::of(pay))
            }
            other => panic!("unexpected request: {other:?}"),
        };
        game.answer(request.id, request.player, answer).unwrap();
    }
    panic!("no end to the questions");
}

/// I cast `spell` from my hand with priority, and it resolves: what its probe recorded, if it is one.
fn cast_and_resolve(game: &mut RulesGame, spell: ObjectId) -> i32 {
    let request = answer_until(game, |_, _| true);
    let RequestKind::Priority { options } = &request.kind else { unreachable!() };
    assert_eq!(request.player, ME);
    let cast = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell)).expect("the spell is castable").clone();
    let life = game.state.player(ME).life;
    game.answer(request.id, request.player, Answer::Act(Action::of(&cast))).unwrap();
    // The spell on the stack is a new object (CR 400.7); it has resolved when it is gone.
    answer_until(game, |g, _| {
        let on_stack = g.state.obj(spell).became;
        !g.state.stack.iter().any(|i| Some(i.object) == on_stack)
    });
    game.state.player(ME).life - life
}

/// Whether the one "Whose Instant" was cast (it is a spell on the stack).
fn cast_whose(game: &RulesGame, card: ObjectId) -> bool {
    game.state.obj(card).became.is_some_and(|spell| game.state.stack.iter().any(|i| i.object == spell))
}

/// The probe named cast by me, with the instant in `zone` (owned by that zone's player), after `first` - both put where they
/// are before it, so that the priority it is cast with offers them: whether the instant was cast. The offer and the cast
/// must agree.
fn probe_with(mut game: RulesGame, probe: &str, zone: Zone, first: impl FnOnce(&mut RulesGame)) -> bool {
    let probe = put(&mut game, probe, ME, Zone::hand(ME));
    let card = put(&mut game, "Whose Instant", zone.player, zone);
    first(&mut game);
    let recorded = cast_and_resolve(&mut game, probe);
    let cast = cast_whose(&game, card);
    assert_eq!(recorded & CAST != 0, cast, "recorded {recorded:b}");
    assert_eq!(recorded & COULD != 0, cast, "the offer and the cast agree: recorded {recorded:b}");
    assert_eq!(recorded & WAYS != 0, cast, "the ways and the cast agree: recorded {recorded:b}");
    cast
}

fn with_magistrate(controller: PlayerId) -> RulesGame {
    let mut game = game();
    put(&mut game, "Drannith Magistrate", controller, Zone::BATTLEFIELD);
    game
}

/// CR 101.2, 109.5, 400.3: under an opponent's Drannith Magistrate I may cast from my own hand, and not from my graveyard,
/// nor from the opponent's hand, which is not mine.
#[test]
fn under_an_opponents_magistrate_only_my_own_hand() {
    assert!(probe_with(with_magistrate(THEM), "Probe I Cast", Zone::hand(ME), |_| {}), "from my own hand");
    assert!(!probe_with(with_magistrate(THEM), "Probe I Cast", Zone::graveyard(ME), |_| {}), "not from my graveyard");
    assert!(!probe_with(with_magistrate(THEM), "Probe I Cast", Zone::hand(THEM), |_| {}), "not from another player's hand");
}

/// "Your opponents": the Magistrate's controller may cast from anywhere a permission lets them, another player's hand
/// included.
#[test]
fn the_magistrates_controller_is_unrestricted() {
    assert!(probe_with(with_magistrate(THEM), "Probe They Cast", Zone::hand(ME), |_| {}), "from my hand");
    assert!(probe_with(with_magistrate(THEM), "Probe They Cast", Zone::graveyard(THEM), |_| {}), "from their graveyard");
}

/// The offer with priority agrees: under an opponent's Magistrate a card in my own hand is offered.
#[test]
fn under_an_opponents_magistrate_my_hand_is_offered_with_priority() {
    let mut game = with_magistrate(THEM);
    let card = put(&mut game, "Whose Instant", ME, Zone::hand(ME));
    let request = answer_until(&mut game, |_, _| true);
    let RequestKind::Priority { options } = &request.kind else { unreachable!() };
    assert!(options.iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)));
}

/// A game with Avatar's Wrath in my hand and four Plains to cast it with.
fn with_wrath() -> RulesGame {
    let mut game = game();
    put(&mut game, "Avatar's Wrath", ME, Zone::hand(ME));
    for _ in 0..4 {
        put(&mut game, "Plains", ME, Zone::BATTLEFIELD);
    }
    game
}

/// I cast Avatar's Wrath, with no target: until my next turn, my opponent can't cast spells from anywhere other than their
/// hand.
fn cast_wrath(game: &mut RulesGame) {
    let wrath = game.state.zone(Zone::hand(ME)).iter().copied().find(|&id| game.cards.get(game.state.obj(id).card).name == "Avatar's Wrath").unwrap();
    cast_and_resolve(game, wrath);
    assert!(game.state.effects.iter().any(|e| matches!(e.kind, EffectKind::CantCastSpellsFrom(THEM, _))));
}

/// CR 101.2, 109.5, 400.3: after an opponent's Avatar's Wrath a player may cast from their own hand, and not from their
/// graveyard, nor from another player's hand; the Wrath's caster is unrestricted.
#[test]
fn after_an_opponents_wrath_only_their_own_hand() {
    assert!(probe_with(with_wrath(), "Probe They Cast", Zone::hand(THEM), cast_wrath), "from their own hand");
    assert!(!probe_with(with_wrath(), "Probe They Cast", Zone::graveyard(THEM), cast_wrath), "not from their graveyard");
    assert!(!probe_with(with_wrath(), "Probe They Cast", Zone::hand(ME), cast_wrath), "not from another player's hand");
    assert!(probe_with(with_wrath(), "Probe I Cast", Zone::hand(THEM), cast_wrath), "its caster may, from their hand");
}

/// CR 611.2a: "until your next turn" - once my next turn begins, my opponent may cast from my hand again.
#[test]
fn the_wrath_ends_with_its_duration() {
    let mut game = with_wrath();
    let first = put(&mut game, "Probe They Cast", ME, Zone::hand(ME));
    let second = put(&mut game, "Probe They Cast", ME, Zone::hand(ME));
    let card = put(&mut game, "Whose Instant", ME, Zone::hand(ME));
    cast_wrath(&mut game);
    assert_eq!(cast_and_resolve(&mut game, first), 0, "barred while the Wrath lasts");
    assert!(!cast_whose(&game, card));
    // On through their turn to my next one: the first priority I get in it.
    answer_until(&mut game, |g, r| r.player == ME && g.state.turn.active == ME && g.state.turn.number > 1);
    assert!(!game.state.effects.iter().any(|e| matches!(e.kind, EffectKind::CantCastSpellsFrom(..))), "the Wrath has ended");
    assert_eq!(cast_and_resolve(&mut game, second), COULD + WAYS + CAST);
    assert!(cast_whose(&game, card));
}

/// A card named `name` owned by `owner`, put on top of their library.
fn put_on_top(game: &mut RulesGame, name: &str, owner: PlayerId) -> ObjectId {
    let card = game.cards.find(name).unwrap();
    let id = game.state.push_obj(Obj::new(card, owner, Zone::library(owner)));
    game.state.zone_insert(Zone::library(owner), 0, id);
    id
}

/// The options I have with priority now.
fn my_options(game: &mut RulesGame) -> Vec<ActionOption> {
    let request = answer_until(game, |_, _| true);
    let RequestKind::Priority { options } = request.kind else { unreachable!() };
    assert_eq!(request.player, ME);
    options
}

fn offers(options: &[ActionOption], kind: ActionKind, card: ObjectId) -> bool {
    options.iter().any(|o| o.kind == kind && o.source == Some(card))
}

/// A game with my Memory Vessel on the battlefield and `on_top` on top of my library, to be exiled by it.
fn with_vessel(on_top: &[&str]) -> (RulesGame, Vec<ObjectId>) {
    let mut game = game();
    put(&mut game, "Memory Vessel", ME, Zone::BATTLEFIELD);
    let tops = on_top.iter().rev().map(|name| put_on_top(&mut game, name, ME)).collect::<Vec<_>>().into_iter().rev().collect();
    (game, tops)
}

/// I activate Memory Vessel, and it resolves: what was on top of my library is in exile, the new objects returned.
fn activate_vessel(game: &mut RulesGame, tops: &[ObjectId]) -> Vec<ObjectId> {
    let vessel = game.state.zone(Zone::BATTLEFIELD).iter().copied().find(|&id| game.cards.get(game.state.obj(id).card).name == "Memory Vessel").unwrap();
    let options = my_options(game);
    let request = game.pending().cloned().unwrap();
    let activate = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(vessel)).expect("the Vessel is activatable").clone();
    game.answer(request.id, request.player, Answer::Act(Action::of(&activate))).unwrap();
    answer_until(game, |g, _| g.state.stack.is_empty());
    assert!(game.state.effects.iter().any(|e| matches!(e.kind, EffectKind::LastingRule { about: Target::Player(THEM), .. })), "a rule for each player");
    tops.iter()
        .map(|&id| {
            let exiled = game.state.obj(id).became.expect("exiled");
            assert!(game.state.obj(exiled).zone.is(ZoneKind::Exile));
            exiled
        })
        .collect()
}

/// Whether the card was played: cast (a spell on the stack) or played as a land (on the battlefield).
fn played(game: &RulesGame, card: ObjectId) -> bool {
    game.state.obj(card).became.is_some_and(|new| game.state.stack.iter().any(|i| i.object == new) || game.state.obj(new).zone.is(ZoneKind::Battlefield))
}

/// The probe named, exiled by my Memory Vessel and cast from exile by its permission, with `card` (an instant or a land) in
/// `zone`, owned by that zone's player: whether it was played. The offer and the play must agree.
fn vessel_probe(probe: &str, card: &str, zone: Zone) -> bool {
    let (mut game, tops) = with_vessel(&[probe]);
    let card = put(&mut game, card, zone.player, zone);
    let [probe] = activate_vessel(&mut game, &tops)[..] else { unreachable!() };
    let recorded = cast_and_resolve(&mut game, probe);
    let played = played(&game, card);
    assert_eq!(recorded & CAST != 0, played, "recorded {recorded:b}");
    assert_eq!(recorded & COULD != 0, played, "the offer and the play agree: recorded {recorded:b}");
    assert_eq!(recorded & WAYS != 0, played, "the ways and the play agree: recorded {recorded:b}");
    played
}

/// CR 101.2, 109.5, 305.1, 400.3: under Memory Vessel's "they can't play cards from their hand" I may neither cast a spell
/// nor play a land from my own hand as an effect resolves, and may do both from another player's hand, which is not mine.
#[test]
fn under_memory_vessel_not_from_my_own_hand_but_from_another_players() {
    assert!(!vessel_probe("Probe I Cast", "Whose Instant", Zone::hand(ME)), "not cast from my own hand");
    assert!(vessel_probe("Probe I Cast", "Whose Instant", Zone::hand(THEM)), "cast from their hand");
    assert!(!vessel_probe("Probe I Play", "Whose Land", Zone::hand(ME)), "no land played from my own hand");
    assert!(vessel_probe("Probe I Play", "Whose Land", Zone::hand(THEM)), "a land played from their hand");
}

/// "They": each player is barred from their own hand alone - my opponent may not cast from their hand, and may from mine.
#[test]
fn under_memory_vessel_each_player_is_barred_from_their_own_hand() {
    assert!(!vessel_probe("Probe They Cast", "Whose Instant", Zone::hand(THEM)), "not from their own hand");
    assert!(vessel_probe("Probe They Cast", "Whose Instant", Zone::hand(ME)), "from my hand");
}

/// With priority: the cards in my hand are not offered, the cards I exiled with the Vessel are, spells and lands alike; and
/// once my next turn begins the rule has ended (CR 611.2a), my hand offered again. On my opponent's turn between, their own
/// hand is barred to them too.
#[test]
fn under_memory_vessel_the_offer_and_the_duration() {
    let (mut game, tops) = with_vessel(&["Whose Instant", "Whose Land"]);
    let instant = put(&mut game, "Whose Instant", ME, Zone::hand(ME));
    let land = put(&mut game, "Whose Land", ME, Zone::hand(ME));
    let their_instant = put(&mut game, "Whose Instant", THEM, Zone::hand(THEM));
    let options = my_options(&mut game);
    assert!(offers(&options, ActionKind::CastSpell, instant) && offers(&options, ActionKind::PlayLand, land), "nothing bars my hand yet");
    let [exiled_instant, exiled_land] = activate_vessel(&mut game, &tops)[..] else { unreachable!() };
    let options = my_options(&mut game);
    assert!(!offers(&options, ActionKind::CastSpell, instant), "my hand's instant is not offered");
    assert!(!offers(&options, ActionKind::PlayLand, land), "nor my hand's land");
    assert!(offers(&options, ActionKind::CastSpell, exiled_instant), "the instant I exiled is");
    assert!(offers(&options, ActionKind::PlayLand, exiled_land), "and the land I exiled");
    // On to their turn: their own hand is barred to them.
    let request = answer_until(&mut game, |g, r| r.player == THEM && g.state.turn.active == THEM);
    let RequestKind::Priority { options } = &request.kind else { unreachable!() };
    assert!(!offers(options, ActionKind::CastSpell, their_instant), "their hand's instant is not offered to them");
    // On to my next turn: the rule has ended.
    answer_until(&mut game, |g, r| r.player == ME && g.state.turn.active == ME && g.state.turn.number > 1 && g.state.turn.step() == Step::PrecombatMain);
    assert!(!game.state.effects.iter().any(|e| matches!(e.kind, EffectKind::LastingRule { .. })), "the rule has ended");
    let options = my_options(&mut game);
    assert!(offers(&options, ActionKind::CastSpell, instant) && offers(&options, ActionKind::PlayLand, land), "my hand is mine to play again");
}

/// CR 611.2c: the rule changes the rules of the game rather than a set fixed as it resolved, so a card that reaches a hand
/// afterwards - one my opponent draws on their turn - is barred to them too.
#[test]
fn under_memory_vessel_a_card_drawn_later_is_barred() {
    let (mut game, tops) = with_vessel(&[]);
    // Eighth from the top of their library: under the seven the Vessel exiles, so the card they draw next.
    let card = game.cards.find("Whose Instant").unwrap();
    let eighth = game.state.push_obj(Obj::new(card, THEM, Zone::library(THEM)));
    game.state.zone_insert(Zone::library(THEM), 7, eighth);
    activate_vessel(&mut game, &tops);
    assert!(game.state.obj(eighth).zone.is(ZoneKind::Library), "not exiled");
    let request = answer_until(&mut game, |g, r| r.player == THEM && g.state.turn.active == THEM && g.state.turn.step() == Step::PrecombatMain);
    let drawn = game.state.zone(Zone::hand(THEM)).iter().copied().find(|&id| game.cards.get(game.state.obj(id).card).name == "Whose Instant").expect("drawn");
    let RequestKind::Priority { options } = &request.kind else { unreachable!() };
    assert!(!offers(options, ActionKind::CastSpell, drawn), "the instant they drew is not offered to them");
}

