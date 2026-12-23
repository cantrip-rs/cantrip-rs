//! Vote (CR 701.38a): "Starting with a specified player and proceeding in turn order, each player votes for one of the
//! given options." Only players still in the game vote (CR 800.4a), and none may abstain. The votes are for permanents or
//! cards (`for_permanents`: Council's Judgment, Custodi Squire) or for words the card names, which have no other rules meaning
//! (CR 701.38b; `for_options`), each told to the later voters as it is cast. "Each player secretly votes for ..., then those
//! votes are revealed" is `secretly_for_options`, `secretly_for_players` and `secretly_for_permanents`: nobody learns a vote
//! before all are cast.
//!
//! "Will of the council" over two words is `first_option_wins`; "council's dilemma" reads both lists of `for_options`.

use cantrip_api::*;

/// Each player still in the game, starting with `first` and proceeding in turn order, votes for one of `candidates`:
/// the votes each candidate got, in the order given. A single candidate takes every vote and nobody is asked.
pub fn for_permanents(g: &mut dyn Game, source: ObjectId, first: PlayerId, candidates: &[ObjectId]) -> Result<Vec<u32>, Suspend> {
    let voters: Vec<PlayerId> = g.state().turn_order_from(first).collect();
    let mut votes = vec![0u32; candidates.len()];
    if candidates.len() == 1 {
        votes[0] = voters.len() as u32;
        return Ok(votes);
    }
    // A voter who has left the game by their turn to vote is no longer one of "each player" (CR 800.4a): no vote. Each vote
    // is told to every player as it is cast, before the next voter votes (CR 101.4b).
    crate::players::each_in_turn(g, &voters, |g, voter| {
        if let Some(card) = crate::choose::card(g, voter, source, Purpose::Vote, candidates.to_vec())?
            && let Some(i) = candidates.iter().position(|&c| c == card)
        {
            votes[i] += 1;
        }
        Ok(())
    })?;
    Ok(votes)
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
    let mut votes: [Vec<PlayerId>; N] = core::array::from_fn(|_| Vec::new());
    crate::players::each_in_turn(g, &voters, |g, voter| {
        let option = ask_for_option::<N>(g, item, card, voter)?;
        votes[option].push(voter);
        Ok(())
    })?;
    Ok(votes)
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
    let mut votes: [Vec<PlayerId>; N] = core::array::from_fn(|_| Vec::new());
    each_in_secret(g, |g, voter| {
        let option = ask_for_option::<N>(g, item, card, voter)?;
        votes[option].push(voter);
        Ok(())
    })?;
    Ok(votes)
}

/// "Each player secretly votes for a player, then those votes are revealed": each voter chooses among the players still in the
/// game, themselves included unless `another` ("votes for another player"). The player each vote is for, one entry a vote.
/// Círdan the Shipwright (a player) and Mob Verdict (another player) print it.
pub fn secretly_for_players(g: &mut dyn Game, item: &StackItem, another: bool) -> Result<Vec<PlayerId>, Suspend> {
    let mut votes = Vec::new();
    each_in_secret(g, |g, voter| {
        let candidates: Vec<PlayerId> = g.state().turn_order_from(voter).filter(|&p| !(another && p == voter)).collect();
        votes.extend(crate::choose::player(g, voter, item.object, candidates, "gets your vote", 0)?);
        Ok(())
    })?;
    Ok(votes)
}

/// "Each player secretly votes for [a permanent], then those votes are revealed": the votes each of `candidates` got, in the
/// order given. A single candidate takes every vote and nobody is asked, as in `for_permanents`. Trap the Trespassers
/// prints it.
pub fn secretly_for_permanents(g: &mut dyn Game, item: &StackItem, candidates: &[ObjectId]) -> Result<Vec<u32>, Suspend> {
    let mut votes = vec![0u32; candidates.len()];
    each_in_secret(g, |g, voter| {
        let card = match candidates {
            &[only] => Some(only),
            _ => crate::choose::card(g, voter, item.object, Purpose::Vote, candidates.to_vec())?,
        };
        if let Some(i) = candidates.iter().position(|&c| Some(c) == card) {
            votes[i] += 1;
        }
        Ok(())
    })?;
    Ok(votes)
}

/// The vote of `voter` for one of the first `N` of `card`'s `labels`, by index.
fn ask_for_option<const N: usize>(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, voter: PlayerId) -> Result<usize, Suspend> {
    let card = g.card_id(card);
    Ok(usize::from(crate::choose::option(g, voter, item.object, card, 0..N as u8)?))
}

/// `vote` for each player still in the game, in turn order from the active player (CR 101.4), none of the votes told to the
/// other players while one is still to be cast (so not `players::each_in_turn`), then all of them, by voter
/// (`ChoicesTold::Together`).
fn each_in_secret(g: &mut dyn Game, mut vote: impl FnMut(&mut dyn Game, PlayerId) -> Result<(), Suspend>) -> Result<(), Suspend> {
    let voters: Vec<PlayerId> = g.state().apnap().collect();
    g.choosing_in_turn(ChoicesTold::Together, &mut |g| {
        for &voter in &voters {
            if crate::players::reached(g, voter) {
                vote(g, voter)?;
            }
        }
        Ok(())
    })
}
