//! Vote (CR 701.38a): "Starting with a specified player and proceeding in turn order, each player votes for one of the
//! given options." Only players still in the game vote (CR 800.4a), and only a text that says "up to one" lets one vote for none
//! of them. The votes are for permanents or cards (`for_permanents`: Council's Judgment, Custodi Squire) or for words the card names, which have no other rules meaning
//! (CR 701.38b; `for_options`), each told to the later voters as it is cast. "Each player secretly votes for ..., then those
//! votes are revealed" is `secretly_for_options`, `secretly_for_players`, `secretly_for_permanents` and
//! `secretly_for_up_to_one_permanent`: nobody learns a vote before all are cast.
//!
//! "Will of the council" over two words is `first_option_wins`; "council's dilemma" reads both lists of `for_options`.
//!
//! "While voting, you may vote an additional time" (`PlayRule::AdditionalVotes`) holds in every one of these: the voter's first
//! vote is compulsory and each further one is theirs to decline, all made in their own turn to vote (the rulings of Tivit,
//! Seller of Secrets). "While voting, you get an additional vote" (`PlayRule::MultipleVotes`, CR 701.38d) is one more compulsory
//! vote, cast with the first; no vote declined takes one of these away. Once every vote is cast each voter has finished voting
//! (`Event::VotingFinished`), which "whenever players finish voting" (`PLAYERS_FINISH_VOTING`) listens for.
//!
//! "You choose how each player votes this turn" (`LastingRuleKind::YouChooseEachVote`) holds in every one of these too: `chooser`
//! says who makes a vote's choice, and the vote stays the voter's own.

use cantrip_api::*;

static VOTE_AGAIN: Question = Question::new("Vote", "vote an additional time?", "", "Vote again", "Stop voting");

/// The votes cast, in order: who cast each, and which choice it was for; None is a vote of "up to one" that was for none, whose
/// voter finishes voting all the same.
type Ballots = Vec<(PlayerId, Option<usize>)>;

/// What a voter answers for one vote: the choice it is for, as `Ballots` keeps it, or None when there is nothing to vote for.
type Vote = Option<Option<usize>>;

/// Who chooses how `voter` votes: `voter`, or the controller of the latest "you choose how each player votes" rule there is, who
/// chooses their own votes too (`LastingRuleKind::YouChooseEachVote`; the rulings of Illusion of Choice). The rule outlasts its
/// controller's leaving the game (CR 611.2a, 800.4a): it is still they who are asked, and the controller of the spell or ability
/// that holds the vote chooses another player to make each choice for them (CR 800.4g, `cantrip_state::stand_in`), so neither an
/// earlier such rule nor the voter takes over.
fn chooser(g: &dyn Game, voter: PlayerId) -> PlayerId {
    let state = g.state();
    let says_so = |kind: &EffectKind| match *kind {
        EffectKind::LastingRule { card, index, .. } => {
            g.card(card).lasting_rules.get(usize::from(index)).is_some_and(|r| r.rule == LastingRuleKind::YouChooseEachVote)
        }
        _ => false,
    };
    let latest = state.effects.iter().filter(|e| says_so(&e.kind)).max_by_key(|e| e.timestamp);
    latest.map_or(voter, |e| e.controller)
}

/// The votes `voter` casts, by `vote` for each, which asks the player it is given (`chooser`) and says the choice voted for: one
/// and the further ones they have, then as many more as they may cast (`Game::additional_votes`) and want to. All are cast at the
/// time of the first (CR 701.38d), so before anyone else's. A voter with nothing to vote for casts none.
fn cast_votes(
    g: &mut dyn Game,
    source: ObjectId,
    voter: PlayerId,
    ballots: &mut Ballots,
    vote: &mut dyn FnMut(&mut dyn Game, PlayerId) -> Result<Vote, Suspend>,
) -> Result<(), Suspend> {
    let chooser = chooser(g, voter);
    let beyond_first = g.additional_votes(voter);
    for _ in 0..=beyond_first.compulsory {
        let Some(choice) = vote(g, chooser)? else { return Ok(()) };
        ballots.push((voter, choice));
    }
    for _ in 0..beyond_first.optional {
        if !crate::effects::ask_may(g, voter, source, Purpose::Ask(&VOTE_AGAIN))? {
            break;
        }
        ballots.extend(vote(g, chooser)?.map(|choice| (voter, choice)));
    }
    Ok(())
}

/// Every vote is cast: each voter has finished voting, with whoever else voted for a choice of theirs and whoever voted for
/// another choice.
fn finish(g: &mut dyn Game, ballots: &[(PlayerId, Option<usize>)]) {
    let mut voters: Vec<PlayerId> = Vec::new();
    for &(voter, _) in ballots {
        if !voters.contains(&voter) {
            voters.push(voter);
        }
    }
    for voter in voters {
        let (mut with, mut against) = (0, 0);
        for &(other, choice) in ballots.iter().filter(|&&(other, choice)| other != voter && choice.is_some()) {
            let set = if ballots.contains(&(voter, choice)) { &mut with } else { &mut against };
            *set |= bit(other);
        }
        g.voting_finished(voter, with, against);
    }
}

fn bit(player: PlayerId) -> u32 {
    1 << player.index()
}

fn you_finish_voting(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::VotingFinished { player, with, against } = *event else { return None };
    let opponents = q.state().opponents(me.controller).fold(0, |set, player| set | bit(player));
    (player == me.controller).then_some(Fired { subject: Target::None, data: [with & opponents, against & opponents] })
}

/// "Whenever players finish voting" (CR 701.38, 603.2): the opponents who voted for a choice its controller voted for and those
/// who voted for one they didn't, an opponent with several votes perhaps both, are `opponents_with_your_vote` and
/// `opponents_with_another_vote`. Erestor of the Council prints it.
pub const PLAYERS_FINISH_VOTING: Trigger = when_asked(EventMask::VOTING_FINISHED, you_finish_voting);

/// "Each opponent who voted for a choice you voted for", of the vote that triggered `item` (`PLAYERS_FINISH_VOTING`), in turn
/// order: those still in the game.
pub fn opponents_with_your_vote(g: &dyn Game, item: &StackItem) -> Vec<PlayerId> {
    g.state().apnap().filter(|&player| item.data[0] & bit(player) != 0).collect()
}

/// "The number of opponents who voted for a choice you didn't vote for", of the vote that triggered `item`: those who did,
/// though one has left the game since.
pub fn opponents_with_another_vote(item: &StackItem) -> u32 {
    item.data[1].count_ones()
}

/// "Each opponent who voted for a choice you didn't vote for", of the vote that triggered `item` (`PLAYERS_FINISH_VOTING`), in
/// turn order: those still in the game. Grudge Keeper prints it.
pub fn opponents_voting_otherwise(g: &dyn Game, item: &StackItem) -> Vec<PlayerId> {
    g.state().apnap().filter(|&player| item.data[1] & bit(player) != 0).collect()
}

/// How many votes each of `n` choices got.
fn tally(ballots: &[(PlayerId, Option<usize>)], n: usize) -> Vec<u32> {
    let mut votes = vec![0; n];
    for choice in ballots.iter().filter_map(|&(_, choice)| choice) {
        votes[choice] += 1;
    }
    votes
}

/// A vote for one of `candidates`, chosen by `chooser`, by index: a single candidate takes it unasked, and none takes none.
fn ask_for_card(g: &mut dyn Game, source: ObjectId, chooser: PlayerId, candidates: &[ObjectId]) -> Result<Vote, Suspend> {
    let card = match candidates {
        &[only] => Some(only),
        _ => crate::choose::card(g, chooser, source, Purpose::Vote, candidates.to_vec())?,
    };
    Ok(candidates.iter().position(|&c| Some(c) == card).map(Some))
}

/// Each player still in the game, starting with `first` and proceeding in turn order, votes for one of `candidates`:
/// the votes each candidate got, in the order given. A single candidate takes every vote and nobody is asked for whom.
pub fn for_permanents(g: &mut dyn Game, source: ObjectId, first: PlayerId, candidates: &[ObjectId]) -> Result<Vec<u32>, Suspend> {
    let voters: Vec<PlayerId> = g.state().turn_order_from(first).collect();
    let mut ballots = Ballots::new();
    // A voter who has left the game by their turn to vote is no longer one of "each player" (CR 800.4a): no vote. Each vote
    // is told to every player as it is cast, before the next voter votes (CR 101.4b).
    crate::players::each_in_turn(g, &voters, |g, voter| {
        cast_votes(g, source, voter, &mut ballots, &mut |g, chooser| ask_for_card(g, source, chooser, candidates))
    })?;
    finish(g, &ballots);
    Ok(tally(&ballots, candidates.len()))
}

/// The candidates tied for the most votes: none when nobody voted.
pub fn most_votes<T: Copy>(candidates: &[T], votes: &[u32]) -> Vec<T> {
    let most = votes.iter().copied().max().unwrap_or(0);
    if most == 0 {
        return Vec::new();
    }
    candidates.iter().zip(votes).filter(|&(_, &v)| v == most).map(|(&c, _)| c).collect()
}

/// "Starting with you, each player votes for [A] or [B]" (CR 701.38a, 701.38b): the options are the first `N` of `card`'s
/// `labels`, in the card's order, and the first voter is the controller of `item`. Who voted for each option, one entry a
/// vote, in the order the votes were cast. Each vote is told to every player before the next voter votes (CR 101.4b).
/// Expropriate, Orchard Elemental and Council Guardian (four colors) print it.
pub fn for_options<const N: usize>(g: &mut dyn Game, item: &StackItem, card: &'static CardDef) -> Result<[Vec<PlayerId>; N], Suspend> {
    let voters: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let mut ballots = Ballots::new();
    crate::players::each_in_turn(g, &voters, |g, voter| {
        cast_votes(g, item.object, voter, &mut ballots, &mut |g, chooser| ask_for_option::<N>(g, item, card, chooser).map(|option| Some(Some(option))))
    })?;
    finish(g, &ballots);
    Ok(voters_by_option(&ballots))
}

/// Who voted for each of `N` options, one entry a vote, in the order the votes were cast.
fn voters_by_option<const N: usize>(ballots: &[(PlayerId, Option<usize>)]) -> [Vec<PlayerId>; N] {
    core::array::from_fn(|option| ballots.iter().filter(|&&(_, choice)| choice == Some(option)).map(|&(voter, _)| voter).collect())
}

/// "Will of the council — Starting with you, each player votes for [A] or [B]. If [A] gets more votes, ... If [B] gets more
/// votes or the vote is tied, ...": whether the first of `card`'s two `labels` got more votes; false is the second sentence,
/// the tie included. Plea for Power, Split Decision, Coercive Portal, Magister of Worth and Tyrant's Choice print it.
pub fn first_option_wins(g: &mut dyn Game, item: &StackItem, card: &'static CardDef) -> Result<bool, Suspend> {
    let [first, second] = for_options::<2>(g, item, card)?;
    Ok(first.len() > second.len())
}

/// "Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If planeswalk gets more votes,
/// planeswalk. If chaos gets more votes or the vote is tied, chaos ensues." The vote takes place in every game (the first two
/// `labels` of `card` are "planeswalk" and "chaos"), but a player may planeswalk only during a Planechase game (CR 701.31a),
/// and "chaos ensues" triggers the chaos ability of a face-up plane card (CR 311.7), of which no other game has any, so
/// neither outcome does anything here. Path of the Animist, Enigma, Ghosthunter, Pyromancer and Schemer print it.
pub fn planeswalk_or_chaos(g: &mut dyn Game, item: &StackItem, card: &'static CardDef) -> Result<(), Suspend> {
    first_option_wins(g, item, card)?;
    Ok(())
}

/// "Each player secretly votes for [A] or [B], then those votes are revealed" (CR 701.38a, 101.4): as `for_options`, but
/// asked in turn order from the active player and told to nobody until every vote is in. Elrond of the White Council and
/// Truth or Consequences print it.
pub fn secretly_for_options<const N: usize>(g: &mut dyn Game, item: &StackItem, card: &'static CardDef) -> Result<[Vec<PlayerId>; N], Suspend> {
    let ballots = each_votes_in_secret(g, item.object, |g, _, chooser| ask_for_option::<N>(g, item, card, chooser).map(|option| Some(Some(option))))?;
    Ok(voters_by_option(&ballots))
}

/// "Each player secretly votes for a player, then those votes are revealed": each voter chooses among the players still in the
/// game, themselves included unless `another` ("votes for another player"). The player each vote is for, one entry a vote.
/// Círdan the Shipwright (a player) and Mob Verdict (another player) print it.
pub fn secretly_for_players(g: &mut dyn Game, item: &StackItem, another: bool) -> Result<Vec<PlayerId>, Suspend> {
    let ballots = each_votes_in_secret(g, item.object, |g, voter, chooser| {
        let candidates: Vec<PlayerId> = g.state().turn_order_from(voter).filter(|&p| !(another && p == voter)).collect();
        Ok(crate::choose::player(g, chooser, item.object, candidates, "gets your vote", 0)?.map(|player| Some(player.index())))
    })?;
    Ok(ballots.into_iter().filter_map(|(_, player)| player).map(|player| PlayerId(player as u8)).collect())
}

/// "Each player secretly votes for [a permanent], then those votes are revealed": the votes each of `candidates` got, in the
/// order given. A single candidate takes every vote and nobody is asked, as in `for_permanents`. Trap the Trespassers
/// prints it.
pub fn secretly_for_permanents(g: &mut dyn Game, item: &StackItem, candidates: &[ObjectId]) -> Result<Vec<u32>, Suspend> {
    let ballots = each_votes_in_secret(g, item.object, |g, _, chooser| ask_for_card(g, item.object, chooser, candidates))?;
    Ok(tally(&ballots, candidates.len()))
}

/// "Each player secretly votes for up to one [permanent], then those votes are revealed": as `secretly_for_permanents`, but each
/// voter may vote for none of them, and so is asked over a single candidate too; one who does has finished voting like the others.
/// `noun` is what one of them is called. Vault 11: Voter's Dilemma prints it.
pub fn secretly_for_up_to_one_permanent(g: &mut dyn Game, item: &StackItem, candidates: &[ObjectId], noun: &'static str) -> Result<Vec<u32>, Suspend> {
    let ballots = each_votes_in_secret(g, item.object, |g, _, chooser| {
        let rule = crate::select::cards(crate::select::up_to(1)).called(noun);
        let voted = crate::choose::select(g, chooser, item.object, Purpose::Vote, candidates.to_vec(), rule)?;
        Ok(Some(voted.first().and_then(|&voted| candidates.iter().position(|&c| c == voted))))
    })?;
    Ok(tally(&ballots, candidates.len()))
}

/// A vote for one of the first `N` of `card`'s `labels`, chosen by `chooser`, by index.
fn ask_for_option<const N: usize>(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, chooser: PlayerId) -> Result<usize, Suspend> {
    let card = g.card_id(card);
    Ok(usize::from(crate::choose::option(g, chooser, item.object, card, 0..N as u8)?))
}

/// The votes each player still in the game casts by `vote` (which is told the voter and who chooses for them), in turn order from
/// the active player (CR 101.4), none of them told to the other players while one is still to be cast, then all of them, by voter
/// (`players::each_in_secret`).
fn each_votes_in_secret(
    g: &mut dyn Game,
    source: ObjectId,
    mut vote: impl FnMut(&mut dyn Game, PlayerId, PlayerId) -> Result<Vote, Suspend>,
) -> Result<Ballots, Suspend> {
    let voters: Vec<PlayerId> = g.state().apnap().collect();
    let mut ballots = Ballots::new();
    crate::players::each_in_secret(g, &voters, |g, voter| cast_votes(g, source, voter, &mut ballots, &mut |g, chooser| vote(g, voter, chooser)))?;
    finish(g, &ballots);
    Ok(ballots)
}
