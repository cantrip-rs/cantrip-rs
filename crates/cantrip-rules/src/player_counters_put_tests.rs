//! Counters put on a player (CR 122.1): poison, energy, experience and rad counters a player gets are recorded as they
//! are put (`Event::PlayerCountersPut`), as many as the replacement effects left (CR 614.1a), with the player who gave them
//! (CR 608.2c, 120.3b), so "whenever you get one or more {E}" triggers on it (CR 603.2) and the history answers how many a player
//! got. Paying energy (CR 107.14) is not getting counters - it is recorded as losing them (`Event::PlayerCountersRemoved`), as is
//! every removal - and a placement of none records nothing. Over test cards:
//! watchers of a player's counters (the energy one with the shared `cantrip_mechanics::triggers::YOU_GET_ENERGY`), a
//! creature with infect, and replacements of counters being put on a player.

use crate::{Cx, Game, Setup, counters, ops};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// "Whenever you get one or more poison counters".
fn you_get_poison(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::PlayerCountersPut { player, kind: PlayerCounter::Poison, amount, .. } if *player == me.controller => {
            Some(Fired { subject: Target::None, data: [*amount, 0] })
        }
        _ => None,
    }
}

/// "Whenever a player gets one or more counters": once for each player of a batch (CR 603.2c), about that player.
fn a_player_gets_counters(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::PlayerCountersPut { player, .. } => Some(Fired { subject: Target::Player(*player), data: [0, u32::from(player.0)] }),
        _ => None,
    }
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static ENERGY_WATCHER: CardDef = CardDef {
    name: "Player Counters Energy Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(cantrip_mechanics::triggers::YOU_GET_ENERGY, nothing, "Whenever you get one or more {E}, do nothing.")],
    ..CardDef::BLANK
};

static POISON_WATCHER: CardDef = CardDef {
    name: "Player Counters Poison Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(
        when_asked(EventMask::PLAYER_COUNTERS, you_get_poison),
        nothing,
        "Whenever you get one or more poison counters, do nothing.",
    )],
    ..CardDef::BLANK
};

static PLAYER_WATCHER: CardDef = CardDef {
    name: "Player Counters Any Player Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(
        when_asked(EventMask::PLAYER_COUNTERS, a_player_gets_counters),
        nothing,
        "Whenever a player gets one or more counters, do nothing.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..CardDef::BLANK
};

/// "Whenever one or more players get one or more counters": once for a whole batch (CR 603.2c).
static PLAYERS_WATCHER: CardDef = CardDef {
    name: "Player Counters Players Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(
        when_asked(EventMask::PLAYER_COUNTERS, a_player_gets_counters),
        nothing,
        "Whenever one or more players get one or more counters, do nothing.",
    )
    .once_per_batch()],
    ..CardDef::BLANK
};

static BEAR: CardDef = CardDef {
    name: "Player Counters Bear",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};

static BLIGHTER: CardDef = CardDef { name: "Player Counters Blighter", keywords: Keywords::of(&[Keyword::Infect]), ..BEAR };

/// "If you would get one or more {E}, you get one {E} instead": what it leaves is what is recorded (CR 614.1a).
fn your_energy(_: &dyn Query, me: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::PlayerCounters(c) if c.player == me.controller && c.energy > 0)
}

fn one_energy(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::PlayerCounters(c) = proposal {
        c.energy = 1;
    }
}

static ONE_ENERGY: CardDef = CardDef {
    name: "Player Counters One Energy",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, your_energy, one_energy, "you get one {E} instead")],
    ..CardDef::BLANK
};

/// "If you would put one or more counters on a player, twice that many are put on them instead" (Vorinclex's).
fn you_put_on_a_player(_: &dyn Query, me: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::PlayerCounters(c) if c.putter == me.controller)
}

fn twice(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::PlayerCounters(c) = proposal {
        c.poison *= 2;
        c.energy *= 2;
        c.experience *= 2;
        c.rad *= 2;
        c.contract *= 2;
    }
}

static DOUBLER: CardDef = CardDef {
    name: "Player Counters Doubler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, you_put_on_a_player, twice, "twice that many on a player")],
    ..CardDef::BLANK
};

/// "You can't get poison counters" (Melira, Sylvok Outcast's).
fn no_poison(_: &dyn Query, me: &Asker, player: PlayerId, kind: PlayerCounter) -> bool {
    player == me.controller && kind == PlayerCounter::Poison
}

static NO_POISON: CardDef = CardDef {
    name: "Player Counters No Poison",
    types: TypeSet::of(&[CardType::Enchantment]),
    player_counter_bans: &[no_poison],
    ..CardDef::BLANK
};

/// "Players can't get counters" (Solemnity's).
fn no_counters(_: &dyn Query, _: &Asker, _: PlayerId, _: PlayerCounter) -> bool {
    true
}

static NO_COUNTERS: CardDef = CardDef {
    name: "Player Counters None",
    types: TypeSet::of(&[CardType::Enchantment]),
    player_counter_bans: &[no_counters],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([
        &ENERGY_WATCHER, &POISON_WATCHER, &PLAYER_WATCHER, &PLAYERS_WATCHER, &BEAR, &BLIGHTER, &ONE_ENERGY, &DOUBLER, &NO_POISON, &NO_COUNTERS,
    ])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g
}

fn put(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), controller, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// An effect of `by`'s gives `player` poison counters (`Game::give_poison`).
fn give_poison(g: &mut Game, player: PlayerId, amount: u32, by: PlayerId) {
    cantrip_api::Game::give_poison(&mut Cx { doer: Some(by), ..cx(g) }, player, amount);
}

/// The counters put on players, in order: on whom, of which kind, how many, the total then, by whom.
fn announced(g: &Game) -> Vec<(PlayerId, PlayerCounter, u32, u32, PlayerId)> {
    g.log
        .iter()
        .filter_map(|r| match r.event {
            Event::PlayerCountersPut { player, kind, amount, total, by } => Some((player, kind, amount, total, by)),
            _ => None,
        })
        .collect()
}

/// The counters players paid or lost, in order: whose, of which kind, how many, how many are left.
fn removed(g: &Game) -> Vec<(PlayerId, PlayerCounter, u32, u32)> {
    g.log
        .iter()
        .filter_map(|r| match r.event {
            Event::PlayerCountersRemoved { player, kind, amount, total } => Some((player, kind, amount, total)),
            _ => None,
        })
        .collect()
}

/// The watcher's triggers waiting to be put on the stack: each one's subject and data.
fn waiting(g: &Game, watcher: ObjectId) -> Vec<(Target, [u32; 2])> {
    g.state.triggers.iter().filter(|t| t.source == watcher).map(|t| (t.subject, t.data)).collect()
}

fn clear_triggers(g: &mut Game) {
    while !g.state.triggers.is_empty() {
        g.state.trigger_remove(0);
    }
}

/// CR 107.14, 122.1, 118.3: energy paid is recorded once for each payment, by a cost as by an effect, with what is left; paying
/// none is no payment. What was paid is asked of the history of that player and that turn.
#[test]
fn energy_paid_is_recorded_once_for_each_payment_and_none_records_nothing() {
    let mut g = game();
    ops::change_energy(&mut cx(&mut g), YOU, 5, YOU);
    ops::change_energy(&mut cx(&mut g), THEM, 1, THEM);
    let records = g.log.len();
    ops::pay_energy(&mut cx(&mut g), YOU, 0);
    assert_eq!(g.log.len(), records, "none paid");
    ops::pay_energy(&mut cx(&mut g), YOU, 2);
    cantrip_api::Game::pay_energy(&mut cx(&mut g), YOU, 3);
    ops::pay_energy(&mut cx(&mut g), THEM, 1);
    assert_eq!(removed(&g), vec![(YOU, PlayerCounter::Energy, 2, 3), (YOU, PlayerCounter::Energy, 3, 0), (THEM, PlayerCounter::Energy, 1, 0)]);
    let c = cx(&mut g);
    let yours = Query::history(&c).select(EventQuery::kind(EventMask::PLAYER_COUNTERS_REMOVED).this_turn().player(YOU));
    assert_eq!(yours.count(), 2);
}

/// How many {E} `player` got this turn, asked of the history.
fn energy_got_this_turn(g: &mut Game, player: PlayerId) -> u32 {
    let c = cx(g);
    Query::history(&c)
        .select(EventQuery::kind(EventMask::PLAYER_COUNTERS).this_turn().player(player))
        .filter_map(|r| match r.event {
            Event::PlayerCountersPut { kind: PlayerCounter::Energy, amount, .. } => Some(amount),
            _ => None,
        })
        .sum()
}

/// Getting three {E} at once is one event: "whenever you get one or more {E}" triggers once, with three for "that much".
/// Each placement is its own event, so a second triggers again. Paying {E} is not getting it, and an opponent's {E} is not
/// yours. The history answers how many you got this turn.
#[test]
fn getting_energy_triggers_once_per_placement_and_never_for_paying_or_an_opponents() {
    let mut g = game();
    let watcher = put(&mut g, &ENERGY_WATCHER, YOU);
    ops::change_energy(&mut cx(&mut g), YOU, 3, YOU);
    assert_eq!(g.state.player(YOU).energy(), 3);
    assert_eq!(announced(&g), vec![(YOU, PlayerCounter::Energy, 3, 3, YOU)]);
    assert_eq!(waiting(&g, watcher), vec![(Target::None, [3, 0])], "one trigger for the three");

    ops::change_energy(&mut cx(&mut g), YOU, 1, YOU);
    assert_eq!(waiting(&g, watcher), vec![(Target::None, [3, 0]), (Target::None, [1, 0])], "a second placement triggers again");
    clear_triggers(&mut g);

    let puts = announced(&g).len();
    ops::change_energy(&mut cx(&mut g), YOU, -2, YOU);
    assert_eq!(g.state.player(YOU).energy(), 2);
    assert_eq!(announced(&g).len(), puts, "paying energy is not getting it");
    assert_eq!(removed(&g), vec![(YOU, PlayerCounter::Energy, 2, 2)], "paying energy is recorded as losing it, with what is left");
    assert!(waiting(&g, watcher).is_empty(), "paying energy is not getting it");

    ops::change_energy(&mut cx(&mut g), THEM, 2, THEM);
    assert_eq!(announced(&g).last(), Some(&(THEM, PlayerCounter::Energy, 2, 2, THEM)));
    assert!(waiting(&g, watcher).is_empty(), "an opponent's energy is not yours");

    assert_eq!(energy_got_this_turn(&mut g, YOU), 4, "three and one, the payment not subtracted");
    assert_eq!(energy_got_this_turn(&mut g, THEM), 2);
}

/// Poison given by an effect (`give_poison`) and experience are recorded with the player who gave them (CR 608.2c); none
/// given records nothing, nor does what a player can't get (CR 101.2).
#[test]
fn poison_and_experience_are_recorded_and_none_records_nothing() {
    let mut g = game();
    let watcher = put(&mut g, &POISON_WATCHER, THEM);
    give_poison(&mut g, THEM, 2, YOU);
    counters::put_on_player(&mut cx(&mut g), YOU, counters::PlayerCounts { experience: 1, ..Default::default() }, YOU);
    assert_eq!(announced(&g), vec![(THEM, PlayerCounter::Poison, 2, 2, YOU), (YOU, PlayerCounter::Experience, 1, 1, YOU)]);
    assert_eq!(waiting(&g, watcher), vec![(Target::None, [2, 0])]);
    clear_triggers(&mut g);

    let records = g.log.len();
    give_poison(&mut g, THEM, 0, YOU);
    ops::change_energy(&mut cx(&mut g), YOU, 0, YOU);
    counters::put_on_player(&mut cx(&mut g), YOU, counters::PlayerCounts::default(), YOU);
    put(&mut g, &NO_POISON, THEM);
    give_poison(&mut g, THEM, 3, YOU);
    assert_eq!(g.state.player(THEM).poison(), 2);
    assert_eq!(g.log.len(), records, "no counters put, nothing recorded");
    assert!(waiting(&g, watcher).is_empty());
}

/// Damage from a source with infect is dealt to a player as poison counters (CR 702.90b, 120.3b), given by that source's
/// controller and announced with the damage, after it.
#[test]
fn infect_damage_to_a_player_records_the_poison_it_gives() {
    let mut g = game();
    let watcher = put(&mut g, &POISON_WATCHER, THEM);
    let blighter = put(&mut g, &BLIGHTER, YOU);
    ops::damage_together(&mut cx(&mut g), &[(blighter, Target::Player(THEM), 3)]);
    assert_eq!(g.state.player(THEM).poison(), 3);
    assert_eq!(announced(&g), vec![(THEM, PlayerCounter::Poison, 3, 3, YOU)]);
    let damage = g.log.iter().position(|r| matches!(r.event, Event::Damage { target: Target::Player(THEM), .. })).expect("the damage");
    let poison = g.log.iter().position(|r| matches!(r.event, Event::PlayerCountersPut { .. })).unwrap();
    assert!(damage < poison, "the result after the damage dealt (CR 120.4)");
    assert_eq!(waiting(&g, watcher), vec![(Target::None, [3, 0])]);
}

/// A replacement effect of counters being put on a player changes the event (CR 614.1a): what it leaves is what is
/// recorded, and what triggers.
#[test]
fn a_replacement_changes_what_is_recorded() {
    let mut g = game();
    let watcher = put(&mut g, &ENERGY_WATCHER, YOU);
    put(&mut g, &ONE_ENERGY, YOU);
    ops::change_energy(&mut cx(&mut g), YOU, 3, YOU);
    assert_eq!(g.state.player(YOU).energy(), 1);
    assert_eq!(announced(&g), vec![(YOU, PlayerCounter::Energy, 1, 1, YOU)]);
    assert_eq!(waiting(&g, watcher), vec![(Target::None, [1, 0])]);

    let mut g = game();
    put(&mut g, &DOUBLER, YOU);
    give_poison(&mut g, THEM, 2, YOU);
    assert_eq!(announced(&g), vec![(THEM, PlayerCounter::Poison, 4, 4, YOU)]);
}

/// A player's counters have no upper limit (CR 122.1, 107.14): poison, energy and experience put past 255 - doubled past it
/// by a replacement, as Vorinclex's - are each counted and recorded in full, a proliferate adds one more to that, and energy
/// is paid out of all of it.
#[test]
fn a_players_counters_count_past_255() {
    let mut g = game();
    put(&mut g, &DOUBLER, YOU);
    give_poison(&mut g, THEM, 200, YOU);
    ops::change_energy(&mut cx(&mut g), YOU, 150, YOU);
    counters::put_on_player(&mut cx(&mut g), YOU, counters::PlayerCounts { experience: 70_000, ..Default::default() }, YOU);
    assert_eq!((g.state.player(THEM).poison(), g.state.player(YOU).energy(), g.state.player(YOU).experience()), (400, 300, 140_000));
    assert_eq!(
        announced(&g),
        vec![
            (THEM, PlayerCounter::Poison, 400, 400, YOU),
            (YOU, PlayerCounter::Energy, 300, 300, YOU),
            (YOU, PlayerCounter::Experience, 140_000, 140_000, YOU),
        ]
    );
    let bear = put(&mut g, &BEAR, YOU);
    g.state.update_frame(0, |f| f.answers.push((Some(YOU), Answer::Targets(vec![Target::Player(YOU), Target::Player(THEM)]))));
    assert!(ops::proliferate(&mut cx(&mut g), YOU, bear).is_ok());
    // Proliferate puts one more of each kind (CR 701.34a), doubled to two.
    assert_eq!((g.state.player(THEM).poison(), g.state.player(YOU).energy(), g.state.player(YOU).experience()), (402, 302, 140_002));
    ops::pay_energy(&mut cx(&mut g), YOU, 290);
    assert_eq!(g.state.player(YOU).energy(), 12);
}

/// Proliferating permanents and players (CR 701.34a) is one simultaneous event: each player gets one more of each kind
/// they have, each kind its own record, with the permanents' counters in the same batch (CR 603.2c). "Whenever you get one
/// or more {E}" triggers once; "whenever a player gets one or more counters" once for each player, however many kinds.
#[test]
fn proliferating_players_records_each_kind_in_one_batch() {
    let mut g = game();
    let energy_watcher = put(&mut g, &ENERGY_WATCHER, YOU);
    let player_watcher = put(&mut g, &PLAYER_WATCHER, YOU);
    let bear = put(&mut g, &BEAR, YOU);
    counters::put(&mut cx(&mut g), bear, CounterKind::PlusOne, 1, YOU, counters::How::Effect);
    counters::put_on_player(&mut cx(&mut g), YOU, counters::PlayerCounts { energy: 2, experience: 1, ..Default::default() }, YOU);
    give_poison(&mut g, THEM, 1, YOU);
    clear_triggers(&mut g);

    let before = g.log.len();
    let chosen = vec![Target::Object(bear), Target::Player(YOU), Target::Player(THEM)];
    g.state.update_frame(0, |f| f.answers.push((Some(YOU), Answer::Targets(chosen))));
    assert!(ops::proliferate(&mut cx(&mut g), YOU, bear).is_ok());
    assert_eq!((g.state.player(YOU).energy(), g.state.player(YOU).experience(), g.state.player(THEM).poison()), (3, 2, 2));
    assert_eq!(g.state.obj(bear).counters(CounterKind::PlusOne), 2);
    let put: Vec<Event> = g.log[before..]
        .iter()
        .map(|r| r.event)
        .filter(|e| matches!(e, Event::PlayerCountersPut { .. } | Event::CountersPut { .. }))
        .collect();
    assert_eq!(
        put,
        vec![
            Event::PlayerCountersPut { player: YOU, kind: PlayerCounter::Energy, amount: 1, total: 3, by: YOU },
            Event::PlayerCountersPut { player: YOU, kind: PlayerCounter::Experience, amount: 1, total: 2, by: YOU },
            Event::PlayerCountersPut { player: THEM, kind: PlayerCounter::Poison, amount: 1, total: 2, by: YOU },
            Event::CountersPut { object: bear, kind: CounterKind::PlusOne, amount: 1, total: 2, by: YOU, types: TypeSet::of(&[CardType::Creature]) },
        ]
    );
    assert_eq!(waiting(&g, energy_watcher), vec![(Target::None, [1, 0])]);
    let players: Vec<Target> = waiting(&g, player_watcher).into_iter().map(|(subject, _)| subject).collect();
    assert_eq!(players, vec![Target::Player(YOU), Target::Player(THEM)], "one for each player");
}

/// Rad counters (CR 122.1i) are counters a player gets as the other kinds are: "each player gets two" is one placement for
/// both players, recorded with who gave them, one batch that "whenever a player gets one or more counters" sees once for each
/// player (CR 603.2c); a replacement of counters put on a player doubles them (CR 614.1a), proliferate adds one (CR 701.34a),
/// and a player who can't get counters gets none (CR 101.2). Removing them takes off as many as there are, at most, and
/// is recorded for as many as were there: losing counters is not getting them.
#[test]
fn rad_counters_are_given_together_replaced_proliferated_and_removed() {
    let mut g = game();
    let watcher = put(&mut g, &PLAYER_WATCHER, YOU);
    cantrip_api::Game::give_rad_together(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, &[(YOU, 2), (THEM, 2)]);
    assert_eq!((g.state.player(YOU).rad(), g.state.player(THEM).rad()), (2, 2));
    assert_eq!(announced(&g), vec![(YOU, PlayerCounter::Rad, 2, 2, YOU), (THEM, PlayerCounter::Rad, 2, 2, YOU)]);
    let players: Vec<Target> = waiting(&g, watcher).into_iter().map(|(subject, _)| subject).collect();
    assert_eq!(players, vec![Target::Player(YOU), Target::Player(THEM)], "one batch, once for each player");
    clear_triggers(&mut g);

    put(&mut g, &DOUBLER, YOU);
    cantrip_api::Game::give_rad(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, THEM, 3);
    assert_eq!(g.state.player(THEM).rad(), 8, "three doubled to six");

    let bear = put(&mut g, &BEAR, YOU);
    g.state.update_frame(0, |f| f.answers.push((Some(YOU), Answer::Targets(vec![Target::Player(YOU)]))));
    assert!(ops::proliferate(&mut cx(&mut g), YOU, bear).is_ok());
    assert_eq!(g.state.player(YOU).rad(), 4, "proliferate's one, doubled to two");

    let puts = announced(&g).len();
    assert_eq!(cantrip_api::Game::remove_player_counters(&mut cx(&mut g), YOU, PlayerCounter::Rad, 3), 3);
    assert_eq!(g.state.player(YOU).rad(), 1);
    assert_eq!(cantrip_api::Game::remove_player_counters(&mut cx(&mut g), THEM, PlayerCounter::Rad, u32::MAX), 8, "all of them");
    assert_eq!(cantrip_api::Game::remove_player_counters(&mut cx(&mut g), THEM, PlayerCounter::Rad, 1), 0, "none left to remove");
    assert_eq!(g.state.player(THEM).rad(), 0);
    assert_eq!(announced(&g).len(), puts, "removing counters is not getting them");
    assert_eq!(removed(&g), vec![(YOU, PlayerCounter::Rad, 3, 1), (THEM, PlayerCounter::Rad, 8, 0)], "each removal of any, and none of none");

    put(&mut g, &NO_COUNTERS, THEM);
    cantrip_api::Game::give_rad_together(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, &[(YOU, 1), (THEM, 1)]);
    assert_eq!((g.state.player(YOU).rad(), g.state.player(THEM).rad()), (1, 0), "Solemnity's ban holds for rad counters");
}

/// "Each opponent gets a poison counter" puts them on every player at the same time (CR 122.1f, 101.4): one batch, which
/// "whenever one or more players get one or more counters" sees once (CR 603.2c), where two gifts are two; each player's are
/// replaced (CR 614.1a), and a player who can't get poison counters gets none while the others do (CR 101.2).
#[test]
fn poison_counters_are_given_to_several_players_together() {
    let mut g = game();
    let watcher = put(&mut g, &PLAYERS_WATCHER, YOU);
    cantrip_api::Game::give_poison_together(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, &[(YOU, 1), (THEM, 2)]);
    assert_eq!(announced(&g), vec![(YOU, PlayerCounter::Poison, 1, 1, YOU), (THEM, PlayerCounter::Poison, 2, 2, YOU)]);
    assert_eq!(waiting(&g, watcher).len(), 1, "one event for both players");
    clear_triggers(&mut g);
    give_poison(&mut g, YOU, 1, YOU);
    give_poison(&mut g, THEM, 1, YOU);
    assert_eq!(waiting(&g, watcher).len(), 2, "one after the other");

    put(&mut g, &DOUBLER, YOU);
    put(&mut g, &NO_POISON, THEM);
    cantrip_api::Game::give_poison_together(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, &[(YOU, 1), (THEM, 1)]);
    assert_eq!((g.state.player(YOU).poison(), g.state.player(THEM).poison()), (4, 3), "two for you, none for them");
}

/// Doubling each kind of counter a player has (CR 701.10e) gives as many more of each as they have, all at once: one event for each
/// kind, one batch for them all (CR 603.2c), a replacement effect changing each kind's own number (CR 614.1a), and none for a kind they
/// have none of. A player with no counters gets none, and nothing is recorded.
#[test]
fn doubling_each_kind_a_player_has_gives_them_all_at_once() {
    for (doubler, poison, energy) in [(false, 6, 2), (true, 9, 3)] {
        let mut g = game();
        cantrip_mechanics::double::each_kind_of_counter_of(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, YOU);
        assert_eq!(announced(&g), vec![], "nothing to double");
        give_poison(&mut g, YOU, 3, THEM);
        ops::change_energy(&mut cx(&mut g), YOU, 1, YOU);
        give_poison(&mut g, THEM, 1, YOU);
        let watcher = put(&mut g, &PLAYERS_WATCHER, YOU);
        if doubler {
            put(&mut g, &DOUBLER, YOU);
        }
        let before = announced(&g).len();
        cantrip_mechanics::double::each_kind_of_counter_of(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, YOU);
        assert_eq!(
            announced(&g)[before..],
            [(YOU, PlayerCounter::Poison, poison - 3, poison, YOU), (YOU, PlayerCounter::Energy, energy - 1, energy, YOU)]
        );
        assert_eq!((g.state.player(YOU).poison(), g.state.player(YOU).energy()), (poison, energy));
        assert_eq!(g.state.player(THEM).poison(), 1, "the other player's stay as they are");
        assert_eq!(waiting(&g, watcher).len(), 1, "one batch");
    }
}

/// Contract counters go the way the other kinds do (CR 122.1): given with who gave them, doubled by a replacement of counters
/// put on a player (CR 614.1a), proliferated (CR 701.34a), stopped by "can't get counters" (CR 101.2) and removed, and no
/// other kind of counter changes with them.
#[test]
fn contract_counters_are_given_replaced_proliferated_and_removed() {
    let mut g = game();
    cantrip_api::Game::give_contract(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, THEM, 1);
    assert_eq!(announced(&g), vec![(THEM, PlayerCounter::Contract, 1, 1, YOU)]);
    let p = g.state.player(THEM);
    assert_eq!((p.contract(), p.rad(), p.poison(), p.energy(), p.experience()), (1, 0, 0, 0, 0));

    put(&mut g, &DOUBLER, YOU);
    cantrip_api::Game::give_contract(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, THEM, 1);
    assert_eq!(g.state.player(THEM).contract(), 3, "one doubled to two");
    let bear = put(&mut g, &BEAR, YOU);
    g.state.update_frame(0, |f| f.answers.push((Some(YOU), Answer::Targets(vec![Target::Player(THEM)]))));
    assert!(ops::proliferate(&mut cx(&mut g), YOU, bear).is_ok());
    assert_eq!(g.state.player(THEM).contract(), 5, "proliferate's one, doubled to two");

    assert_eq!(cantrip_api::Game::remove_player_counters(&mut cx(&mut g), THEM, PlayerCounter::Contract, 4), 4);
    assert_eq!((g.state.player(THEM).contract(), g.state.player(THEM).rad()), (1, 0));
    put(&mut g, &NO_COUNTERS, THEM);
    cantrip_api::Game::give_contract(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, THEM, 1);
    assert_eq!(g.state.player(THEM).contract(), 1, "Solemnity's ban holds for contract counters");
}

/// Suncleanser's effects (CR 101.2, 611.2b), of a resolved ability: the object, or the player, gets no counters of any kind, from an
/// effect or from damage that is still dealt (its 2018-07-13 rulings), and no other object or player is held; both end the moment their
/// source leaves the battlefield, and neither begins once it has.
#[test]
fn a_resolved_effect_bars_counters_while_its_source_stays() {
    use cantrip_api::Game as _;
    let during = Duration::WhileSourceOnBattlefield;
    let put_on = |g: &mut Game, id, kind| {
        counters::put(&mut cx(g), id, kind, 1, THEM, counters::How::Effect);
        g.state.obj(id).counters(kind)
    };
    let banned_player = |g: &mut Game| !cx(g).can_get_counters(THEM, PlayerCounter::Energy);
    let mut g = game();
    let [source, held, free] = [YOU, THEM, THEM].map(|p| put(&mut g, &BEAR, p));
    let blighter = put(&mut g, &BLIGHTER, YOU);
    cx(&mut g).add_effect(source, held, EffectKind::CantHaveCounters, during);
    cx(&mut g).add_player_effect(YOU, source, EffectKind::PlayerCantGetCounters(THEM), during);

    for kind in [CounterKind::PlusOne, CounterKind::MinusOne, CounterKind::Charge] {
        assert!(cx(&mut g).counters_banned(held, THEM, kind));
        assert_eq!((put_on(&mut g, held, kind), put_on(&mut g, free, kind)), (0, 1), "{kind:?}");
    }
    let life = g.state.player(THEM).life;
    ops::damage_together(&mut cx(&mut g), &[(blighter, Target::Object(held), 1), (blighter, Target::Player(THEM), 3)]);
    assert_eq!((g.state.obj(held).counters(CounterKind::MinusOne), g.state.obj(held).damage), (0, 0));
    assert_eq!((g.state.player(THEM).poison(), g.state.player(THEM).life), (0, life));
    assert_eq!(g.log.iter().filter(|r| matches!(r.event, Event::Damage { .. })).count(), 2, "dealt all the same");
    for kind in PlayerCounter::ALL {
        assert!(!cx(&mut g).can_get_counters(THEM, kind) && cx(&mut g).can_get_counters(YOU, kind), "{kind:?}");
    }
    assert!(announced(&g).is_empty());

    ops::exile_all(&mut cx(&mut g), &[source]);
    assert_eq!(put_on(&mut g, held, CounterKind::PlusOne), 1);
    assert!(!banned_player(&mut g));
    // Its source gone, neither begins.
    cx(&mut g).add_effect(source, free, EffectKind::CantHaveCounters, during);
    cx(&mut g).add_player_effect(YOU, source, EffectKind::PlayerCantGetCounters(THEM), during);
    assert_eq!(put_on(&mut g, free, CounterKind::PlusOne), 2);
    assert!(!banned_player(&mut g) && g.state.effects.is_empty());
}

/// The object back from another zone is a new one, which the effect knows nothing of (CR 400.7).
#[test]
fn an_object_barred_from_counters_that_changes_zones_is_free_of_it() {
    let mut g = game();
    let [source, held] = [YOU, THEM].map(|p| put(&mut g, &BEAR, p));
    cantrip_api::Game::add_effect(&mut cx(&mut g), source, held, EffectKind::CantHaveCounters, Duration::WhileSourceOnBattlefield);
    let exiled = ops::exile_all(&mut cx(&mut g), &[held])[0];
    let back = ops::move_to(&mut cx(&mut g), exiled, Zone::BATTLEFIELD);
    counters::put(&mut cx(&mut g), back, CounterKind::PlusOne, 1, THEM, counters::How::Effect);
    assert_eq!(g.state.obj(back).counters(CounterKind::PlusOne), 1);
}
