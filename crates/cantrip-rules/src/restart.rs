//! Restarting the game (CR 728): the game under way ends, and the players still in it start another.
//!
//! What of a game does not outlast it is decided in two places, and nowhere else. The state: `GameState::restart` begins a new one as
//! the constructor does and names the little that is kept (docs/engine-design.md, "A restarted game"). The history: the events
//! of the ended game go to `Game::past`, so `Game::log`, which is all the rules and the cards read, begins with the new
//! game. What is left to do here is what the rules say of the cards: every one goes back to its owner's deck, wherever it was, but the
//! few the effect leaves in exile.

use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

use crate::{Cx, merge, ops, turn};

/// A card that will be part of the new game: its owner, where it begins it, whose commander it is, and what exiled it, for one left in
/// exile.
#[derive(Clone, Copy)]
struct Brought {
    card: CardId,
    owner: PlayerId,
    zone: Zone,
    commander: Option<ObjectId>,
    exiled: Option<ExileLink>,
}

/// The spell or ability resolving restarts the game (CR 728.1), leaving the cards `left_in_exile` there (CR 728.5), and goes on at its
/// stage `next` once the new game's opening is done, just before the first turn's untap step (CR 728.4): its frame waits below the
/// opening's.
pub(crate) fn restart(cx: &mut Cx, next: u16, left_in_exile: &[ObjectId]) {
    let item = *cx.resolving().expect("only a spell or ability that resolves restarts the game");
    let starting = item.controller;
    // The game ends (CR 728.1), so its face-down permanents and spells are revealed (CR 708.9). Nobody wins, loses or draws it.
    ops::reveal_face_down(cx);
    let cards = involved(cx, left_in_exile);
    let emblems = begun_with(cx);
    // The cards are in the new game, but none of these objects: each ends, as it last was (CR 113.7a), and becomes nothing.
    let gone: Vec<(Zone, ObjectId)> = cx.s().zones.iter().flatten().map(|&id| (cx.s().obj(id).zone, id)).collect();
    ops::cease_together(cx, &gone);
    cx.record(Event::GameRestarted { player: starting });

    let was = cx.s().agenda[cx.frame].clone();
    cx.g.past.append(&mut cx.g.log);
    let records = cx.g.past.len() as u32;
    cx.st().restart(records, &gone);
    cx.st().update_turn(|t| (t.starting, t.active, t.priority) = (starting, starting, starting));
    // What the resolution goes on with: the ability itself, on no stack of the new game, and its frame at the next stage. Where its
    // questions of the past would begin is the new game's beginning. What that stage asks as any code does (`Game::ask`: how a card it
    // puts onto the battlefield enters) redoes the stage alone, from its start, so the frame is not a staged one until it asks as one.
    cx.st().resolves_off_the_stack(StackItem { since: 0, tapped_since: 0, ..item });
    let mut frame = Frame::new(was.kind);
    (frame.stage, frame.scratch, frame.target_check) = (next, was.scratch, was.target_check);
    cx.st().frame_push(frame);
    cx.st().frame_push(Frame::new(FrameKind::Opening));
    (cx.frame, cx.cursor) = (0, 0);

    deal(cx, cards);
    // A variant's emblems begin the game with their player's vanguard card (CR 902.3).
    for (player, emblem) in emblems {
        ops::begin_with_emblem(cx, emblem, player);
    }
}

/// The cards of the game that are in the new one (CR 728.2), in the order each owner takes them up: every card of a player in the game,
/// whatever zone it is in, phased out or face down, whoever controls it, and those brought in from outside the game. A token,
/// an emblem and a copy of a card are none. The cards outside the game stay outside: no player may move cards between their
/// deck and their sideboard (Karn Liberated's ruling).
fn involved(cx: &Cx, left_in_exile: &[ObjectId]) -> Vec<Brought> {
    let s = cx.s();
    let mut all = Vec::new();
    for owner in s.apnap() {
        // The library first, as it lies: a script that fixes the shuffle (`FixedShuffle::Keep`) deals the new hand from its top.
        let library = s.zone(Zone::library(owner)).iter();
        let rest = s.zones.iter().flatten().filter(|&&id| s.obj(id).zone != Zone::library(owner) && s.obj(id).owner == owner);
        for &id in library.chain(rest) {
            let obj = s.obj(id);
            let stays = obj.zone.is(ZoneKind::Exile) && left_in_exile.contains(&id);
            // A merged permanent is represented by several cards, each a card of its own again.
            let physical: Vec<(CardId, Option<ObjectId>)> = match merge::components(cx, id) {
                Some(parts) => parts.iter().filter(|p| !p.token).map(|p| (p.card, p.commander_id)).collect(),
                None if obj.is_card() && !cx.cards().is_emblem(obj) => vec![(obj.card, obj.commander_id)],
                None => Vec::new(),
            };
            for (card, commander) in physical {
                let def = cx.card(card);
                // A dungeon card is brought into the game as a player ventures, and is part of no deck (CR 309.2, 309.2a).
                if !def.dungeon.is_empty() {
                    continue;
                }
                let zone = if stays {
                    Zone::exile(owner)
                } else if obj.zone.is(ZoneKind::Sideboard) {
                    obj.zone
                } else if commander.is_some() {
                    // CR 103.2c, 903.6: from the deck into the command zone.
                    Zone::COMMAND
                } else if def.attraction_lights != 0 {
                    // The supplementary deck its player begins with (CR 103.3a, 718.2).
                    Zone::attraction_deck(owner)
                } else {
                    Zone::library(owner)
                };
                all.push(Brought { card, owner, zone, commander, exiled: obj.exiled.filter(|_| stays) });
            }
        }
    }
    all
}

/// The emblems a variant had each player begin the game with (`Setup::variant`): made before its first turn, by no ability.
fn begun_with(cx: &Cx) -> Vec<(PlayerId, CardId)> {
    let s = cx.s();
    let of_the_deal = |&&id: &&ObjectId| cx.cards().is_emblem(s.obj(id)) && s.obj(id).controlled_since == 0 && s.made_by(id).is_none();
    s.zone(Zone::COMMAND).iter().filter(of_the_deal).map(|&id| (s.obj(id).owner, s.obj(id).card)).collect()
}

/// Puts the cards where they begin the new game, each a new object, and shuffles each player's deck and Attraction deck (CR 103.3,
/// 103.3a), the starting player's first.
fn deal(cx: &mut Cx, cards: Vec<Brought>) {
    // Ids go by card, not by where each was, so that an id says nothing of what a player knew of the cards before the shuffle.
    let mut by_card: Vec<usize> = (0..cards.len()).collect();
    by_card.sort_by_key(|&at| (cards[at].owner.0, cards[at].card));
    let mut ids = vec![ObjectId::NONE; cards.len()];
    for at in by_card {
        let Brought { card, owner, zone, commander, exiled } = cards[at];
        let mut obj = Obj::new(card, owner, zone);
        (obj.commander, obj.commander_id, obj.exiled) = (commander.is_some(), commander, exiled);
        ids[at] = cx.st().push_obj(obj);
    }
    for (id, card) in ids.into_iter().zip(&cards) {
        cx.st().zone_push(card.zone, id);
    }
    for player in cx.s().apnap().collect::<Vec<_>>() {
        for deck in [Zone::library(player), Zone::attraction_deck(player)] {
            if !cx.s().zone(deck).is_empty() {
                turn::shuffle(cx.st(), deck);
            }
        }
    }
}
