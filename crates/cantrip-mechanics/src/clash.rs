//! Clash (CR 701.30): each clashing player reveals the top card of their library at the same time, then each in turn order
//! from the active player puts theirs on the top or the bottom; one wins only if their card had a higher mana value than the
//! other. Lorwyn and Morningtide print it as "clash with an opponent".
//!
//! How a card uses it:
//! - "Clash with an opponent. If you win, [effect]": `if clash::with_an_opponent(g, item)?.won { .. }`. "That player" in what
//!   follows is the opponent clashed with, `Clash::opponent`.
//! - "Clash with defending player", or with any player the text names: `clash::with(g, item, player)`.
//! - "Clash with an opponent. If you win, return this spell to its owner's hand": `clash::return_this_spell_if_you_win`.
//! - "Clash with an opponent. If you win, put a +1/+1 counter on this creature": `clash::grow_if_you_win`.
//! - "Whenever you win a clash": the trigger `clash::YOU_WIN_A_CLASH`. "Whenever you clash" is a trigger of the card's own on
//!   `EventMask::CLASHED`, and an "if you won" in its effect is that event's `won`, carried in the trigger's `data`.
//!
//! The clash asks questions, so what the card must know of the game before it (the controller of a spell it counters) is read
//! before the call. The clash happens whatever became of the effect before it, unless the whole spell has no legal target
//! left (CR 608.2b).

use crate::{choose, effects, players, top_of_library};
use cantrip_api::*;

const PUT_ON_BOTTOM: Question = Question::new(
    "PutRevealedOnBottom",
    "put the card you revealed on the bottom of your library?",
    "If you don't, it stays on top",
    "Bottom",
    "Top",
);

/// How a clash went for the player the text calls "you".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clash {
    /// The other player who clashed; none if there was nobody to clash with, and then there was no clash.
    pub opponent: Option<PlayerId>,
    /// Whether "you" won. A clash not won need not have been lost: with equal mana values nobody wins (CR 701.30d).
    pub won: bool,
}

/// "Clash with an opponent" (CR 701.30b): the controller chooses an opponent as this resolves, with no target, and the two of
/// them clash (`with`). A lone opponent is not asked about. Broken Ambitions, Captivating Glance and Weed Strangle print it.
pub fn with_an_opponent(g: &mut dyn Game, item: &StackItem) -> Result<Clash, Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let opponent = match opponents[..] {
        [only] => Some(only),
        _ => choose::player(g, item.controller, item.object, opponents, "clashes with you", 0)?,
    };
    match opponent {
        Some(opponent) => with(g, item, opponent),
        None => Ok(Clash { opponent: None, won: false }),
    }
}

/// "Clash with [player]" (CR 701.30): the ability's controller and `opponent` reveal the top cards of their libraries at the same
/// time, each then says in turn order from the active player where theirs goes, the later one knowing what the earlier one
/// chose (CR 101.4b), and the cards move together (CR 701.30c). A player whose library is empty reveals nothing and is asked
/// nothing: any card revealed against that has the higher mana value (CR 701.30d). The cards stay revealed until they have moved.
/// Each of the two has then clashed (`Event::Clashed`). Nothing happens if `opponent` has left the game. Marvo, Deep Operative
/// clashes with the defending player.
pub fn with(g: &mut dyn Game, item: &StackItem, opponent: PlayerId) -> Result<Clash, Suspend> {
    let you = item.controller;
    if g.state().player(opponent).lost {
        return Ok(Clash { opponent: None, won: false });
    }
    let revealed = |g: &dyn Game, player: PlayerId| top_of_library(g, player, 1).first().copied();
    let clashing: Vec<PlayerId> = g.state().apnap().filter(|&p| p == you || p == opponent).collect();
    let cards: Vec<(PlayerId, ObjectId)> = clashing.iter().filter_map(|&p| Some((p, revealed(&*g, p)?))).collect();
    for &(player, card) in &cards {
        g.begin_effect_reveal(player, &[card]);
    }
    // No card is less than a card with mana value 0.
    let value = |player: PlayerId| cards.iter().find(|&&(p, _)| p == player).map(|&(_, card)| g.mana_value(card));
    let (yours, theirs) = (value(you), value(opponent));
    let mut to_bottom: Vec<(PlayerId, ObjectId)> = Vec::new();
    players::each_in_turn(g, &clashing, |g, player| {
        if let Some(&(_, card)) = cards.iter().find(|&&(p, _)| p == player)
            && effects::ask_may(g, player, item.object, Purpose::Ask(&PUT_ON_BOTTOM))?
        {
            to_bottom.push((player, card));
        }
        Ok(())
    })?;
    for &(player, card) in &to_bottom {
        g.arrange_library(player, &[], &[card]);
    }
    for &(_, card) in &cards {
        g.end_effect_reveal(&[card]);
    }
    for &player in &clashing {
        g.clashed(player, if player == you { yours > theirs } else { theirs > yours });
    }
    Ok(Clash { opponent: Some(opponent), won: yours > theirs })
}

/// "Clash with an opponent. If you win, return [this spell] to its owner's hand" (CR 701.30, 400.3): from the stack, as the spell
/// resolves, so it is never put into a graveyard. Recross the Paths, Release the Ants, Research the Deep, Redeem the Lost,
/// Revive the Fallen and Titan's Revenge print it.
pub fn return_this_spell_if_you_win(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if with_an_opponent(g, item)?.won {
        effects::return_this_to_hand(g, item)?;
    }
    Ok(())
}

/// "Clash with an opponent. If you win, put a +1/+1 counter on this creature" (CR 701.30, 122.1): on the permanent the ability came
/// from, if it is still there (CR 400.7). Adder-Staff Boggart, Bog Hoodlums, Nath's Elite, Oaken Brawler and Paperfin Rascal
/// print it.
pub fn grow_if_you_win(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if with_an_opponent(g, item)?.won && is_live(g, item.object) {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

fn you_win_a_clash(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Clashed { player, won } = *event else { return None };
    if won && player == me.controller { Fired::PLAIN } else { None }
}

/// "Whenever you win a clash" (CR 701.30d, 603.2): its controller did, whatever spell or ability had them clash and whoever controlled
/// it. Marvo, Deep Operative prints it.
pub const YOU_WIN_A_CLASH: Trigger = when_asked(EventMask::CLASHED, you_win_a_clash);
