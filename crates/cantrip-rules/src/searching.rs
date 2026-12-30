//! Players searching libraries (CR 701.23): the one procedure every library search goes through (`Game::searching`), and what
//! lasts exactly as long as a player searches their own library - "You control your opponents while they're searching their
//! libraries" (CR 724.2, `CardDef::controls_searchers`) and "While an opponent is searching their library, they exile each card
//! they find" (`CardDef::exiles_found`).
//!
//! The control is a `ControlsPlayer` effect (`Duration::WhileSearching`) for each such static ability, with its permanent's
//! timestamp (CR 613.7a): the newest of all the effects that control the player works (CR 724.1a, 613.10), Mindslaver's among them,
//! and the next works on if its controller leaves. Which abilities there are is read from the board as the search begins and again
//! as a player leaves the game during it (`renew_control`), the only thing that changes the board while a player is asked what to
//! find. Whose searches are under way is bookkeeping of the run (`Takeback::searching`): a run that stopped at a question makes the
//! search, and the control, again.

use cantrip_api::*;

use crate::static_rules::sources;
use crate::{Cx, R, ops, resolve};

/// One exile that would replace what is done with a card found (`CardDef::exiles_found`): the permanent whose ability it is, the
/// player who may play the card, how, and by what (CR 601.3).
#[derive(Clone, Copy)]
struct Exile {
    of: ObjectId,
    card: CardId,
    controller: PlayerId,
    by: Grant,
    grant: PlayGrant,
    hint: &'static str,
}

/// `Game::searching`: `find` with each search the effect can cause under way, then what was found of each. A search the effect
/// can't cause is none (`Game::may_search`): `find` is carried out without it, for the other zones searched with the library. So is
/// one of a player who has left the game before it, or of a library that left with its player (CR 800.4a): one who said that they would
/// search, and conceded while another player was still asked, never looked.
pub(crate) fn carry_out(cx: &mut Cx, searches: &[LibrarySearch], find: &mut dyn FnMut(&mut dyn cantrip_api::Game) -> Result<Vec<Vec<ObjectId>>, Suspend>) -> Result<Vec<Vec<ObjectId>>, Suspend> {
    let can_be = |s: &LibrarySearch| cx.s().in_game(s.searcher) && cx.s().in_game(s.library) && cantrip_api::Game::may_search(&*cx, s.searcher, s.library);
    let made: Vec<bool> = searches.iter().map(can_be).collect();
    let theirs = |(s, made): (&LibrarySearch, &bool)| (*made && s.searcher == s.library).then_some(s.searcher);
    let own: Vec<PlayerId> = searches.iter().zip(&made).filter_map(theirs).collect();
    debug_assert!(cx.g.takeback.searching.is_empty(), "a library searched while another search goes on");
    cx.g.takeback.searching = own;
    renew_control(cx);
    let mut found = find(cx)?;
    debug_assert_eq!(found.len(), searches.len(), "what was found, of each search");
    for (search, _) in searches.iter().zip(&made).filter(|&(_, &made)| made) {
        searched(cx, *search);
    }
    exile_found(cx, searches, &mut found).map_err(|_| Suspend)?;
    cx.g.takeback.searching.clear();
    renew_control(cx);
    Ok(found)
}

/// Records the search (CR 701.23): once for all of one effect's searches of one library by one player before it is shuffled
/// (CR 701.23h, `Cx::search_goes_on`).
pub(crate) fn searched(cx: &mut Cx, search: LibrarySearch) {
    if !cx.search_goes_on(search.searcher, search.library) {
        cx.emit(Event::Searched { player: search.searcher, library: search.library });
    }
}

/// The control of the players searching their libraries is made what the board gives now: for each of them, one effect of each
/// ability that controls them. Nothing where nothing controls and nothing did.
///
/// Who controls a player changes no characteristic, permission or state a state trigger watches (CR 724.3, 603.8), so nothing is
/// judged for it, and an instruction the search is a part of goes on as one.
pub(crate) fn renew_control(cx: &mut Cx) {
    let searching = |e: &ContinuousEffect| e.duration == Duration::WhileSearching;
    let begins = controls(cx);
    if begins.is_empty() && !cx.s().effects.iter().any(searching) {
        return;
    }
    let before = resolve::player_controllers(cx.s());
    cx.st().effects_retain(|e| !searching(e));
    for effect in begins {
        cx.st().effect_push(effect);
    }
    ops::record_player_control(cx, &before);
}

/// The effects that control the players searching their libraries now (`CardDef::controls_searchers`).
fn controls(cx: &Cx) -> Vec<ContinuousEffect> {
    let mut effects = Vec::new();
    if cx.g.takeback.searching.is_empty() {
        return effects;
    }
    for t in sources(cx, &[RuleList::ControlsSearchers]) {
        for &player in cx.g.takeback.searching.iter().filter(|&&p| cx.s().in_game(p)) {
            if t.def.controls_searchers.iter().enumerate().any(|(k, rule)| rule(cx, &t.asker(cx, RuleList::ControlsSearchers, k), player)) {
                let kind = EffectKind::ControlsPlayer(player);
                let timestamp = cx.s().obj(t.id).timestamp;
                effects.push(ContinuousEffect { source: t.id, controller: t.controller, timestamp, affected: t.id, kind, duration: Duration::WhileSearching, words: Words::NONE });
            }
        }
    }
    effects
}

/// The exiles that apply to what `player`, searching their library, finds: one of each player who may then play the card, as which
/// of one player's own it is makes no difference.
fn exiles(cx: &Cx, player: PlayerId) -> Vec<Exile> {
    let mut exiles: Vec<Exile> = Vec::new();
    for t in sources(cx, &[RuleList::ExilesFound]) {
        for (k, rule) in t.def.exiles_found.iter().enumerate() {
            let same = |e: &Exile| e.controller == t.controller && e.grant == rule.grant;
            if !exiles.iter().any(same) && (rule.applies)(cx, &t.asker(cx, RuleList::ExilesFound, k), player) {
                let by = Grant::new(t.id, cx.cards().rule(t.card, RuleList::ExilesFound, k));
                exiles.push(Exile { of: t.id, card: t.card, controller: t.controller, by, grant: rule.grant, hint: rule.hint });
            }
        }
    }
    exiles
}

/// Whether what `player` finds is exiled instead of put where the instruction says: they are searching their library, and an exile
/// applies. What the question of what to find then says is done with it (`told`).
fn is_exiled(cx: &Cx, player: PlayerId) -> bool {
    cx.g.takeback.searching.contains(&player) && !exiles(cx, player).is_empty()
}

/// The question `kind` about what `player` finds, asked in a search under way: with what will be done with the cards, where that is
/// exile instead.
pub(crate) fn told(cx: &Cx, player: PlayerId, kind: &mut RequestKind) {
    match kind {
        RequestKind::SearchLibrary { destination, .. } if is_exiled(cx, player) => *destination = SearchDestination::Exile,
        RequestKind::ChooseCards { purpose, .. } if is_exiled(cx, player) => *purpose = Purpose::Exile,
        _ => {}
    }
}

/// "They exile each card they find" (`CardDef::exiles_found`): every card found by a player searching their own library, in whatever
/// zone the search found it, is exiled, all of them together, and the exile's controller may play it from now on; `found`
/// keeps only the others, so that the rest of the instruction finds none of them (the ruling: it can't see where they went).
///
/// Which exile applies to each is chosen as a part of that one event (`Cx::one_event`): a player who leaves the game at one of those
/// questions leaves before any card is exiled, their exile with them (CR 800.4a), and it is all chosen again of those left.
fn exile_found(cx: &mut Cx, searches: &[LibrarySearch], found: &mut [Vec<ObjectId>]) -> R<()> {
    if cx.g.takeback.searching.is_empty() || crate::layers::rule_sources(cx.cards(), cx.s(), RuleList::set(&[RuleList::ExilesFound]), false).is_empty() {
        return Ok(());
    }
    let exiled = cx.one_event(|cx| -> R<Vec<(ObjectId, Exile)>> {
        let mut exiled = Vec::new();
        for (search, found) in searches.iter().zip(found.iter_mut()) {
            if search.searcher != search.library || !cx.g.takeback.searching.contains(&search.searcher) {
                continue;
            }
            let mut kept = Vec::new();
            for &card in found.iter() {
                match which_exile(cx, search.searcher, card)? {
                    Some(exile) => exiled.push((card, exile)),
                    None => kept.push(card),
                }
            }
            *found = kept;
        }
        let cards: Vec<ObjectId> = exiled.iter().map(|&(card, _)| card).collect();
        ops::exile_all(cx, &cards);
        Ok(exiled)
    })?;
    for (card, exile) in exiled {
        if let Some(card) = cx.s().obj(card).became
            && cx.s().obj(card).zone.is(ZoneKind::Exile)
            && cx.s().in_game(exile.controller)
        {
            cx.permit_by(Playable::Card(card), exile.by, exile.controller, exile.grant);
        }
    }
    Ok(())
}

/// The exile that applies to `card`, which `player` found: with exiles of more than one player, the card's owner chooses (CR 616.1),
/// each card for itself - which is the player controlling them (CR 724.5) - and none is left to replace anything once one has.
fn which_exile(cx: &mut Cx, player: PlayerId, card: ObjectId) -> R<Option<Exile>> {
    let exiles = exiles(cx, player);
    if exiles.len() < 2 {
        return Ok(exiles.first().copied());
    }
    let ask = RequestKind::ChooseReplacement {
        subject: Some(card),
        life: None,
        sources: exiles.iter().map(|e| e.of).collect(),
        hints: exiles.iter().map(|e| e.hint.into()).collect(),
        hint_words: Vec::new(),
        damage: None,
        turn: false,
        part: None,
        counters: Vec::new(),
        draw: false,
        mana: false,
    };
    let publishes = cx.publishes_choices().then(|| crate::Publishes {
        source: ObjectId::NONE,
        to: ChosenTo::ApplyFirst,
        shape: crate::Shape::Effects(exiles.iter().map(|e| Some((ChoiceMade::Effect { of: e.of, hint: e.hint, card: e.card, words: WordsKey::PRINTED }, None))).collect()),
    });
    let chosen = match cx.ask_publishing(player, ask, publishes) {
        Ok(Answer::Index(i)) => exiles.get(i as usize).copied(),
        Ok(_) => None,
        Err(stop) => return Err(stop),
    };
    Ok(Some(chosen.unwrap_or(exiles[0])))
}

#[cfg(test)]
#[path = "searching_tests.rs"]
mod searching_tests;
