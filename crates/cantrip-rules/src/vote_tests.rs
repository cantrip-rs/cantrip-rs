//! A vote (CR 701.38) with three players: "while voting, you may vote an additional time" (`PlayRule::AdditionalVotes`) and what
//! each voter is told once every vote is cast (`Event::VotingFinished`). Test-only cards: a permanent with an ability that holds
//! a vote for "red" or "blue", one that gives its controller an additional vote, and one whose rule has its controller choose every
//! vote this turn (`LastingRuleKind::YouChooseEachVote`).

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::vote;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const LEFT: PlayerId = PlayerId(1);
const RIGHT: PlayerId = PlayerId(2);

fn council(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let [aye, nay] = vote::for_options::<2>(g, item, &COUNCIL)?;
    g.add_counters(item.object, CounterKind::PlusOne, aye.len() as i32);
    g.add_counters(item.object, CounterKind::Charge, nay.len() as i32);
    Ok(())
}

/// Marks what its controller's trigger is told: a counter for each opponent of a kind.
fn finished(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let with = vote::opponents_with_your_vote(g, item).len() as i32;
    g.add_counters(item.object, CounterKind::PlusOne, with);
    g.add_counters(item.object, CounterKind::Charge, vote::opponents_with_another_vote(item) as i32);
    Ok(())
}

static COUNCIL: CardDef = CardDef {
    name: "Vote Test Council",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(Cost::NONE, council, "Each player votes for aye or nay.")],
    labels: &["aye", "nay"],
    ..CardDef::BLANK
};
fn secret_council(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let [aye, nay] = vote::secretly_for_options::<2>(g, item, &SECRET)?;
    g.add_counters(item.object, CounterKind::PlusOne, aye.len() as i32);
    g.add_counters(item.object, CounterKind::Charge, nay.len() as i32);
    Ok(())
}

static SECRET: CardDef = CardDef {
    name: "Vote Test Secret Council",
    abilities: &[ability(Cost::NONE, secret_council, "Each player secretly votes for aye or nay.")],
    ..COUNCIL
};
static AGAIN: CardDef = CardDef {
    name: "Vote Test Second Voice",
    types: TypeSet::of(&[CardType::Artifact]),
    play_rules: &[PlayRule::AdditionalVotes(1)],
    ..CardDef::BLANK
};
/// "While voting, you get an additional vote."
static TWICE: CardDef = CardDef { name: "Vote Test Representative", play_rules: &[PlayRule::MultipleVotes(1)], ..AGAIN };
static LISTENER: CardDef = CardDef {
    name: "Vote Test Listener",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(vote::PLAYERS_FINISH_VOTING, finished, "Whenever players finish voting, mark who voted how.")],
    ..CardDef::BLANK
};
/// "You choose how each player votes this turn." as a permanent, whose rule a test makes itself (`choose_votes`).
static ILLUSION: CardDef = CardDef {
    name: "Vote Test Illusion",
    types: TypeSet::of(&[CardType::Artifact]),
    lasting_rules: &[LastingRule {
        text: "You choose how each player votes this turn.",
        rule: LastingRuleKind::YouChooseEachVote,
        applies: |_, _, _, _| false,
    }],
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Vote Test Filler", types: TypeSet::of(&[CardType::Land]), has_cost: false, ..CardDef::BLANK };

fn put(g: &mut Game, def: &'static CardDef, player: PlayerId) -> ObjectId {
    let mut obj = Obj::new(g.cards.id_of(def), player, Zone::BATTLEFIELD);
    obj.timestamp = g.state.timestamp();
    let id = g.state.push_obj(obj);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

/// Three players at your first main phase, a council under your control.
fn game() -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&COUNCIL, &SECRET, &AGAIN, &TWICE, &LISTENER, &ILLUSION, &FILLER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let council = put(&mut g, &COUNCIL, YOU);
    (g, council)
}

/// `player` chooses how each player votes for the rest of the turn.
fn choose_votes(g: &mut Game, player: PlayerId) {
    let source = put(g, &ILLUSION, player);
    let item = crate::actions::stack_item(StackKind::Spell, source, AbilityRef::spell(g.cards.id_of(&ILLUSION)), player, &[]);
    let mut cx = crate::Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    cantrip_api::Game::add_lasting_rule(&mut cx, &item, 0, Target::None, Duration::EndOfTurn);
}

/// Holds the vote and plays the stack out. `votes` answers each question of the vote in order: who is asked, and "aye", "nay", or
/// "again" / "enough" to an additional vote; every one is asked, and no other.
fn hold(g: &mut Game, council: ObjectId, votes: &[(PlayerId, &str)]) -> Vec<(PlayerId, u32, u32)> {
    let start = g.log.len();
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(council)).expect("the ability is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    let mut votes = votes.iter();
    for _ in 0..40 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            kind => {
                let &(player, vote) = votes.next().unwrap_or_else(|| panic!("nobody else is asked, but {:?} is: {kind:?}", r.player));
                assert_eq!(r.player, player);
                match (kind, vote) {
                    (RequestKind::May { .. }, "again") => Answer::Yes,
                    (RequestKind::May { .. }, "enough") => Answer::No,
                    (RequestKind::ChooseModes { .. }, "aye") => Answer::Modes(vec![0]),
                    (RequestKind::ChooseModes { .. }, "nay") => Answer::Modes(vec![1]),
                    other => panic!("unexpected {other:?}"),
                }
            }
        };
        g.answer(r.id, r.player, answer).unwrap();
    }
    assert!(votes.next().is_none(), "a vote was not asked for");
    g.log[start..].iter().filter_map(|r| if let Event::VotingFinished { player, with, against } = r.event { Some((player, with, against)) } else { None }).collect()
}

fn marks(g: &Game, id: ObjectId) -> (i32, i32) {
    (g.state.obj(id).counters(CounterKind::PlusOne), g.state.obj(id).counters(CounterKind::Charge))
}

#[test]
fn each_voter_is_told_who_agreed_and_who_did_not() {
    let (mut g, council) = game();
    let finished = hold(&mut g, council, &[(YOU, "aye"), (LEFT, "nay"), (RIGHT, "aye")]);
    assert_eq!(finished, vec![(YOU, 0b100, 0b010), (LEFT, 0, 0b101), (RIGHT, 0b001, 0b010)]);
    assert_eq!(marks(&g, council), (2, 1));
}

/// The additional votes are made with the first, before the next player votes, one for each such permanent, and any may be
/// declined, which ends that player's voting; nobody else gets one.
#[test]
fn additional_votes_add_up_and_may_be_declined() {
    let (mut g, council) = game();
    put(&mut g, &AGAIN, YOU);
    put(&mut g, &AGAIN, YOU);
    hold(&mut g, council, &[(YOU, "aye"), (YOU, "again"), (YOU, "nay"), (YOU, "again"), (YOU, "nay"), (LEFT, "aye"), (RIGHT, "aye")]);
    assert_eq!(marks(&g, council), (3, 2));

    let (mut g, council) = game();
    put(&mut g, &AGAIN, YOU);
    put(&mut g, &AGAIN, YOU);
    hold(&mut g, council, &[(YOU, "aye"), (YOU, "enough"), (LEFT, "nay"), (RIGHT, "nay")]);
    assert_eq!(marks(&g, council), (1, 2));
}

/// A vote that may be cast is offered in a secret vote as in an open one, and may be declined there too.
#[test]
fn an_additional_vote_may_be_cast_or_declined_in_a_secret_vote() {
    for (again, votes) in [(true, (2, 2)), (false, (2, 1))] {
        let (mut g, _) = game();
        let council = put(&mut g, &SECRET, YOU);
        put(&mut g, &AGAIN, YOU);
        let more: &[(PlayerId, &str)] = if again { &[(YOU, "again"), (YOU, "nay")] } else { &[(YOU, "enough")] };
        hold(&mut g, council, &[&[(YOU, "aye")], more, &[(LEFT, "nay"), (RIGHT, "aye")]].concat());
        assert_eq!(marks(&g, council), votes);
    }
}

/// CR 701.38d: the votes an effect gives a player are cast when their first is and none of them is declined; two such effects give
/// two more, and beside them the additional votes that may be cast are asked for once those are, in an open vote and in a secret one.
#[test]
fn multiple_votes_add_up_and_are_not_declined() {
    let with_three_votes = |secret: bool| {
        let (mut g, open) = game();
        let council = if secret { put(&mut g, &SECRET, YOU) } else { open };
        put(&mut g, &TWICE, LEFT);
        put(&mut g, &AGAIN, LEFT);
        put(&mut g, &TWICE, LEFT);
        (g, council)
    };
    for secret in [false, true] {
        let (mut g, council) = with_three_votes(secret);
        let finished = hold(&mut g, council, &[(YOU, "aye"), (LEFT, "nay"), (LEFT, "aye"), (LEFT, "nay"), (LEFT, "again"), (LEFT, "nay"), (RIGHT, "aye")]);
        assert_eq!(marks(&g, council), (3, 3));
        assert_eq!(finished, vec![(YOU, 0b110, 0b010), (LEFT, 0b101, 0), (RIGHT, 0b011, 0b010)]);

        let (mut g, council) = with_three_votes(secret);
        put(&mut g, &TWICE, RIGHT);
        hold(&mut g, council, &[(YOU, "aye"), (LEFT, "nay"), (LEFT, "nay"), (LEFT, "nay"), (LEFT, "enough"), (RIGHT, "aye"), (RIGHT, "aye")]);
        assert_eq!(marks(&g, council), (3, 3));
    }
}

/// A player who chooses how each player votes chooses each of the votes a voter has, and the voter is asked nothing.
#[test]
fn a_player_who_chooses_each_vote_chooses_a_voters_multiple_votes() {
    let (mut g, council) = game();
    put(&mut g, &TWICE, RIGHT);
    choose_votes(&mut g, YOU);
    hold(&mut g, council, &[(YOU, "aye"), (YOU, "aye"), (YOU, "nay"), (YOU, "nay")]);
    assert_eq!(marks(&g, council), (2, 2));
}

/// An opponent who voted for both is among those who voted for your choice and those who voted for another (Erestor's ruling), and is
/// told of each other voter once.
#[test]
fn a_player_with_two_votes_can_agree_and_disagree() {
    let (mut g, council) = game();
    put(&mut g, &AGAIN, LEFT);
    let listener = put(&mut g, &LISTENER, YOU);
    let finished = hold(&mut g, council, &[(YOU, "aye"), (LEFT, "aye"), (LEFT, "again"), (LEFT, "nay"), (RIGHT, "nay")]);
    assert_eq!(finished, vec![(YOU, 0b010, 0b110), (LEFT, 0b101, 0), (RIGHT, 0b010, 0b011)]);
    assert_eq!(marks(&g, listener), (1, 2), "one opponent with your vote, two with another");
}

/// The trigger is for its controller's own vote: an opponent's listener hears of theirs, once a vote.
#[test]
fn the_trigger_is_told_of_its_controllers_vote() {
    let (mut g, council) = game();
    let yours = put(&mut g, &LISTENER, YOU);
    let theirs = put(&mut g, &LISTENER, LEFT);
    hold(&mut g, council, &[(YOU, "aye"), (LEFT, "nay"), (RIGHT, "aye")]);
    assert_eq!(marks(&g, yours), (1, 1));
    assert_eq!(marks(&g, theirs), (0, 2));
}

/// Another player chooses every vote, their own among them, and each stays its voter's: who agreed with whom is told by voter.
#[test]
fn a_player_who_chooses_each_vote_is_asked_for_every_voter() {
    let (mut g, council) = game();
    choose_votes(&mut g, LEFT);
    let finished = hold(&mut g, council, &[(LEFT, "aye"), (LEFT, "nay"), (LEFT, "aye")]);
    assert_eq!(finished, vec![(YOU, 0b100, 0b010), (LEFT, 0, 0b101), (RIGHT, 0b001, 0b010)]);
    assert_eq!(marks(&g, council), (2, 1));
}

/// "That player first takes their normal vote with you choosing the result, then that player decides whether they are taking the
/// additional vote. If there is an additional vote, you again choose the result" (the ruling of Illusion of Choice).
#[test]
fn the_voter_decides_on_an_additional_vote_and_the_chooser_makes_it() {
    let (mut g, council) = game();
    put(&mut g, &AGAIN, RIGHT);
    choose_votes(&mut g, YOU);
    hold(&mut g, council, &[(YOU, "aye"), (YOU, "aye"), (YOU, "nay"), (RIGHT, "again"), (YOU, "nay")]);
    assert_eq!(marks(&g, council), (2, 2));
}

/// The latest such rule holds, whoever made it (the ruling of Illusion of Choice).
#[test]
fn the_latest_to_choose_each_vote_does() {
    for (first, latest) in [(RIGHT, LEFT), (LEFT, RIGHT)] {
        let (mut g, council) = game();
        choose_votes(&mut g, first);
        choose_votes(&mut g, latest);
        hold(&mut g, council, &[(latest, "aye"), (latest, "aye"), (latest, "nay")]);
    }
}

/// The rule lasts though its controller has left the game (CR 611.2a, 800.4a), and an earlier one of another player's doesn't take
/// over: another opponent of the council's controller makes each choice (CR 800.4g), LEFT being the only one there is, and it is
/// told as theirs (CR 101.4b).
#[test]
fn another_opponent_makes_the_choices_of_a_chooser_who_left_the_game() {
    let (mut g, council) = game();
    choose_votes(&mut g, YOU);
    choose_votes(&mut g, RIGHT);
    g.state.update_player(RIGHT, |p| p.lost = true);
    let finished = hold(&mut g, council, &[(LEFT, "aye"), (LEFT, "nay")]);
    assert_eq!(finished, vec![(YOU, 0, 0b010), (LEFT, 0, 0b001)]);
    let told: Vec<PlayerId> = g.log.iter().filter_map(|r| matches!(r.event, Event::Chose { .. }).then(|| r.event.player())?).collect();
    assert_eq!(told, vec![LEFT, LEFT]);
    assert_eq!(marks(&g, council), (1, 1));
}
