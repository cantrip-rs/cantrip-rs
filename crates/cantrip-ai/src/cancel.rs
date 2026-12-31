//! The AI's cancel guard (docs/ai-player-plan.md, "Answers"): an action a seat gives up is not offered again while the
//! board it was given up on stands. A cast or an activation cancelled part way is undone (CR 734.1), so without the
//! guard the same position is offered the same action, and a policy that liked it chooses it, cancels it and chooses it
//! again.
//!
//! The board is the game's position less the loop watch, the RNG, the next timestamp and the append-only history
//! (`board_hash`). None of those is what a cancelled action changes: its undo leaves the board as it was. The hash is
//! the AI's, not the engine's: the engine records the position, and the AI decides what "the same board" is for it.
//!
//! Three guards, from narrowest to widest:
//!
//! - An action it cancels (a cast or an activation, at priority or while a spell or ability resolves) is not offered
//!   again while the board is the same. A staged cast can be cancelled at more than one request, so each board keeps
//!   its own cancelled cards, and one board does not replace another.
//! - A cast cancelled while an ability resolves is not offered by that same ability again until priority returns.
//!   Uldaros Theorix's copies add history across the undo, so the board can look different.
//! - An action whose payment was cancelled is not offered again until the turn changes or a land is played: the same
//!   unpayable equip, with no change to the mana, would otherwise be chosen, cancelled and chosen again.
//!
//! An activation that resolves can lead nowhere too: a free equip moved from one creature to another and back. No cancel
//! ends that loop, and the engine leaves it to the player (`docs/rules-exceptions.md`, RX-4). `Repeats` counts the
//! activations a seat makes in one position in a turn, and an ability that goes round in circles is not offered again that
//! turn (`CancelGuard::circling`).
//!
//! The network's `Payment` uses the guard around each answer, and the search keeps one per line and per seat, filtering
//! the requests it plays as the real game would (`crate::search`).

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hash, Hasher};

use cantrip_engine::visibility::{knows_face, observable};
use cantrip_engine::*;
use cantrip_obs::InfoMode;

use crate::knowledge::{Knowledge, front};

/// A hash of the board, leaving out what a cancelled action does not change: the loop watch, the RNG, the next
/// timestamp, and the append-only history a cast or activation adds without moving a permanent (`members`,
/// `left_stack`, `spill_targets` and `share_arena`). A cancelled action's undo leaves this board unchanged, so the
/// same card is filtered from the next request's choices and a new position offers it again.
///
/// foldhash with a fixed seed: the hash is taken several times a search step, and it is the same in every process. The
/// guard only compares it for equality, and it never leaves the process.
///
/// Its top `PRINT_BITS` bits are the board's print (`board_print`), a hash of a small part of the board, and the rest
/// the top bits of the hash of all of it: two boards whose prints differ have different hashes whatever the rest is, so
/// a guard that holds no board of the present print needs no hash of the board at all (`CancelGuard::filtered`).
pub fn board_hash(state: &GameState) -> u64 {
    with_print(board_print(state), board_rest(state))
}

/// The bits of a board's hash that are its print.
const PRINT_BITS: u32 = 16;

fn with_print(print: u16, rest: u64) -> u64 {
    (u64::from(print) << (64 - PRINT_BITS)) | (rest >> PRINT_BITS)
}

/// The print of the board `hash` is of.
fn print_of(hash: u64) -> u16 {
    (hash >> (64 - PRINT_BITS)) as u16
}

/// A board's print: a hash of the players (life, pools), the turn, which object is in which zone and in what order, and
/// how many objects and stack items there are - a few hundred bytes of the hundred thousand `board_hash` reads, and what
/// nearly every action changes (a card cast is a new object in another zone, mana made is a pool, a turn begun is the
/// turn). Every part is part of `board_hash`'s board, so equal boards have equal prints.
pub(crate) fn board_print(state: &GameState) -> u16 {
    let mut h = foldhash::fast::FixedState::with_seed(1).build_hasher();
    (&state.players, &state.turn, &state.zones, state.stack.len(), state.objects.len()).hash(&mut h);
    h.finish() as u16
}

thread_local! {
    /// For tests (`hash_every_board`): `CancelGuard::filtered` hashes every board whole, as it did before the print.
    static HASH_EVERY_BOARD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The requests `CancelGuard::filtered` answered on this thread without hashing the board.
    static BOARDS_NOT_HASHED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// For tests that show the print changes nothing: on this thread, whether `CancelGuard::filtered` hashes every board
/// whole whatever its print; it returns how many boards it had not hashed so far, and starts that count again.
#[doc(hidden)]
pub fn hash_every_board(on: bool) -> u64 {
    HASH_EVERY_BOARD.with(|w| w.set(on));
    BOARDS_NOT_HASHED.with(|n| n.replace(0))
}

/// The hash of the whole board, before its print is put in (`board_hash`).
fn board_rest(state: &GameState) -> u64 {
    let mut h = foldhash::fast::FixedState::with_seed(0).build_hasher();
    (
        &state.players,
        &state.restricted_mana,
        &state.counter_stamps,
        &state.mana_from,
        &state.noted,
    )
        .hash(&mut h);
    state.objects.hash(&mut h);
    state.zones.hash(&mut h);
    state.stack.hash(&mut h);
    state.turn.hash(&mut h);
    state.effects.hash(&mut h);
    (&state.triggers, &state.delayed, &state.permissions).hash(&mut h);
    (&state.attackers, &state.blocks, &state.extra_turns).hash(&mut h);
    state.agenda.hash(&mut h);
    state.outcome.hash(&mut h);
    h.finish()
}

/// Whether a `ChooseCards` purpose is a cast: a card chosen for one of these is an action that can be cancelled, and
/// so the one a cancelled action filters out.
fn is_cast(purpose: Purpose) -> bool {
    matches!(
        purpose,
        Purpose::Cast
            | Purpose::CastFree
            | Purpose::CastCopyFree
            | Purpose::CastCopyFreeWithin(_)
            | Purpose::CastTransformedFree
            | Purpose::CastForMadness
            | Purpose::CastFoundOrHand
            | Purpose::CastOrBottom
            | Purpose::CastForMiracleCost(_)
    )
}

fn request_source(request: &Request) -> Option<ObjectId> {
    match &request.kind {
        RequestKind::ChooseCards { source, .. }
        | RequestKind::ChooseTarget { source, .. }
        | RequestKind::ChooseModes { source, .. }
        | RequestKind::ChooseCostPayment { source, .. }
        | RequestKind::PayCosts { source, .. }
        | RequestKind::UnlessPays { source, .. }
        | RequestKind::ChooseColors { source, .. }
        | RequestKind::ChooseName { source, .. }
        | RequestKind::ChooseSubtype { source, .. }
        | RequestKind::ChooseNumber { source, .. }
        | RequestKind::May { source, .. }
        | RequestKind::ChoosePlayer { source, .. }
        | RequestKind::TapToReduce { source, .. } => Some(*source),
        _ => None,
    }
}

fn cancels(answer: &Answer) -> bool {
    match answer {
        Answer::Cancel => true,
        Answer::Act(a) => a.kind == ActionKind::CancelCasting,
        _ => false,
    }
}

/// `request` without the attacks or blocks that cost something, where it asks again for a declaration taken back because its
/// costs were not paid (`AttackRules::taken_back`, `BlockRequirements::taken_back`): a seat that answers alike each time
/// would declare the same creatures, give up the same payment and be asked again forever. A cost is never a requirement
/// (CR 508.1d, 509.1c), so a declaration that pays nothing is always legal - but for the attacks of a group another player
/// chose (Master Warcraft, `AttackRules::for_the_group`), all of which attack. Where no declaration of the group is free the
/// question stays as it is: a group given up is not chosen again (`AttackRules::refused`), so that ends by itself. `None` for
/// that and for any other request.
fn without_costs(request: &Request) -> Option<Request> {
    match &request.kind {
        RequestKind::DeclareAttackers { eligible, players, planeswalkers, battles, requirements, costs, .. } if requirements.taken_back => {
            if requirements.chosen_by.is_some() && !requirements.only_who {
                let targets = attack_targets(players, planeswalkers, battles);
                if requirements.solve(eligible, &targets, costs).0 < requirements.most {
                    return None;
                }
            }
            let mut free = request.clone();
            if let RequestKind::DeclareAttackers { requirements, .. } = &mut free.kind {
                // Every attack that costs anything, mana or not, has its entry in `costs`, once.
                requirements.barred.extend(costs.iter().map(|c| (c.attacker, c.target)));
            }
            Some(free)
        }
        RequestKind::DeclareBlockers { requirements, .. } if requirements.taken_back => {
            let mut free = request.clone();
            if let RequestKind::DeclareBlockers { allowed, requirements, .. } = &mut free.kind {
                allowed.retain(|&(blocker, attacker)| requirements.free(blocker, attacker));
            }
            Some(free)
        }
        _ => None,
    }
}

/// A seat's cancelled actions and what it is in the middle of (docs/ai-player-plan.md, "Answers"). The network keeps
/// one around each answer (`crate::net::Payment`); the search keeps one per line and per seat (`crate::search`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CancelGuard {
    /// Each board a cancelled action was given up on, and the cards whose casts or activations were cancelled there. A
    /// staged cast can be cancelled at more than one request, so one board does not replace another.
    pub(crate) cancelled: Vec<(u64, Vec<&'static str>)>,
    /// The last action the seat began (a cast or an activation), its source, and the board before it: what a later
    /// cancel is of.
    pub(crate) pending: Option<(u64, Option<ObjectId>, &'static str)>,
    /// A cast cancelled while an ability resolves: the ability offering it, the cards given up, and the turn. The
    /// board can differ across the undo (Uldaros Theorix's copy of a card does), so this filters the offer until
    /// priority returns.
    pub(crate) resolution: Option<(ObjectId, Vec<&'static str>, u32)>,
    /// The card the seat last chose at priority to cast or to activate an ability of: what a cancel cancels.
    pub(crate) casting: Option<&'static str>,
    /// Actions an unpayable payment cancelled this turn, by card name: not offered again until the turn changes or
    /// a land is played.
    pub(crate) turn_cancelled: Option<(u32, Vec<&'static str>)>,
    /// The abilities that went round in circles this turn (`Repeats`), by source and index: not offered again until the
    /// turn changes.
    pub(crate) circling: Option<(u32, Vec<Ability>)>,
}

/// A guard with its boards named by place (`CancelGuard::canonical`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Canonical {
    cancelled: Vec<(usize, Vec<&'static str>)>,
    pending: Option<(Option<usize>, Option<ObjectId>, &'static str)>,
    resolution: Option<(ObjectId, Vec<&'static str>, u32)>,
    casting: Option<&'static str>,
    turn_cancelled: Option<(u32, Vec<&'static str>)>,
    circling: Option<(u32, Vec<Ability>)>,
}

/// A cancel a search is about to play: what to record once the game has undone the action.
pub(crate) struct Cancelled {
    source: Option<ObjectId>,
    name: &'static str,
    payment: bool,
}

impl CancelGuard {
    /// Whether the guard has nothing to filter or roll: a request then needs no board hash.
    pub(crate) fn is_empty(&self) -> bool {
        self.cancelled.is_empty()
            && self.pending.is_none()
            && self.resolution.is_none()
            && self.turn_cancelled.is_none()
            && self.circling.is_none()
    }

    /// `request` with the actions cancelled on the game's present board filtered out, after the turn and priority
    /// rollovers that make the guard current for this request.
    pub fn filtered(&mut self, game: &Game, request: &Request) -> Request {
        if self.is_empty() {
            return without_costs(request).unwrap_or_else(|| request.clone());
        }
        // The board is hashed only where a board the guard holds could be this one: `filtered_on` compares it with the
        // boards cancelled on, and at a priority with the board the pending action began on, and a board of another
        // print is another board. With none of this print, any hash of this print compares as the board's own would.
        let print = board_print(&game.state);
        let priority = matches!(request.kind, RequestKind::Priority { .. });
        let held = HASH_EVERY_BOARD.with(|w| w.get())
            || self.cancelled.iter().any(|(hash, _)| print_of(*hash) == print)
            || (priority && self.pending.is_some_and(|(hash, _, _)| print_of(hash) == print));
        if !held {
            BOARDS_NOT_HASHED.with(|n| n.set(n.get() + 1));
        }
        let board = if held { with_print(print, board_rest(&game.state)) } else { with_print(print, 0) };
        #[cfg(debug_assertions)]
        {
            let mut whole = self.clone();
            let request_whole = whole.filtered_on(game, board_hash(&game.state), request);
            let mut fast = self.clone();
            let request_fast = fast.filtered_on(game, board, request);
            debug_assert!(whole == fast && request_whole == request_fast, "the guard filters by the board's print as by its whole hash");
        }
        self.filtered_on(game, board, request)
    }

    /// `filtered`, on a board the caller has already hashed.
    pub(crate) fn filtered_on(&mut self, game: &Game, board: u64, request: &Request) -> Request {
        if self
            .turn_cancelled
            .as_ref()
            .is_some_and(|(turn, _)| *turn != game.state.turn.number)
        {
            self.turn_cancelled = None;
        }
        if self.circling.as_ref().is_some_and(|(turn, _)| *turn != game.state.turn.number) {
            self.circling = None;
        }
        if matches!(request.kind, RequestKind::Priority { .. }) {
            // An action begun on this board and a priority on it again was undone (a cost could not be paid, for
            // instance): it is not offered again here, even though no answer said "cancel".
            if matches!(self.pending, Some((hash, _, _)) if hash == board)
                && let Some((_, source, name)) = self.pending.take()
            {
                self.record_cancel(game, board, source, name, true);
            }
            self.resolution = None;
        } else if self
            .resolution
            .as_ref()
            .is_some_and(|(_, _, turn)| *turn != game.state.turn.number)
        {
            self.resolution = None;
        }
        self.filtered_at(game, request, board)
    }

    /// `request` with the actions cancelled on `board` filtered out, without changing the guard.
    pub(crate) fn filtered_at(&self, game: &Game, request: &Request, board: u64) -> Request {
        if let Some(free) = without_costs(request) {
            return free;
        }
        let board_names: &[&str] = self
            .cancelled
            .iter()
            .find(|(hash, _)| *hash == board)
            .map_or(&[], |(_, names)| names.as_slice());
        let resolution_names: &[&str] = match &self.resolution {
            Some((source, names, turn))
                if *turn == game.state.turn.number && request_source(request) == Some(*source) =>
            {
                names
            }
            _ => &[],
        };
        let turn_names: &[&str] = match &self.turn_cancelled {
            Some((turn, names)) if *turn == game.state.turn.number => names,
            _ => &[],
        };
        let circling: &[Ability] = match &self.circling {
            Some((turn, abilities)) if *turn == game.state.turn.number => abilities,
            _ => &[],
        };
        if board_names.is_empty() && resolution_names.is_empty() && turn_names.is_empty() && circling.is_empty() {
            return request.clone();
        }
        let cancelled = |name: &str| {
            board_names.iter().any(|n| *n == name)
                || resolution_names.iter().any(|n| *n == name)
                || turn_names.iter().any(|n| *n == name)
        };
        let mut request = request.clone();
        match &mut request.kind {
            RequestKind::Priority { options } => {
                options.retain(|o| o.source.is_none_or(|source| !cancelled(game.name(source))));
                options.retain(|o| ability_of(o.kind, o.source, o.index).is_none_or(|a| !circling.contains(&a)));
            }
            RequestKind::ChooseCards {
                purpose,
                cards,
                rule,
                ..
            } if is_cast(*purpose) => {
                let keep = |id: &ObjectId| !cancelled(game.name(*id));
                let exact = matches!(rule.count, Count::Exactly(_));
                cards.retain(keep);
                if let Some(among) = &mut rule.among {
                    among.retain(keep);
                }
                // A choice that cannot be left empty is left as it was; the answer guard still refuses the action.
                if cards.is_empty() && exact {
                    return request;
                }
            }
            // An "unless pays" (ward, a tax) whose payment was given up is declined, not paid and given up again.
            RequestKind::UnlessPays {
                source, options, ..
            } if cancelled(game.name(*source)) => {
                options.retain(|o| o.kind == ActionKind::DeclineCost);
            }
            _ => {}
        }
        request
    }

    /// Notes the answer given to `request` by the real game, where `board` is the board before it.
    pub fn note(&mut self, game: &Game, board: u64, request: &Request, answer: &Answer) {
        self.note_cancel(game, board, request, answer);
        self.note_action(game, board, request, answer);
        self.note_choice(game, request, answer);
    }

    /// Notes `answer` before a search plays it, while the objects it names still exist. It returns the cancelled
    /// action to record after the undo, when the answer cancels: the board a cancel is recorded at is the one its undo
    /// returns to, which a later request in the line will see.
    pub(crate) fn before(
        &mut self,
        game: &Game,
        request: &Request,
        answer: &Answer,
    ) -> Option<Cancelled> {
        if !cancels(answer) {
            if Self::stores_action(request, answer) {
                self.note_action(game, board_hash(&game.state), request, answer);
            }
            self.note_choice(game, request, answer);
            return None;
        }
        let payment = matches!(answer, Answer::Act(a) if a.kind == ActionKind::CancelCasting);
        let pending = self.pending.take();
        let found = match pending {
            Some((_, source, name)) => Some((source, name)),
            None => self.cancelled_action(game, request),
        };
        self.note_choice(game, request, answer);
        let (source, name) = found?;
        Some(Cancelled {
            source,
            name,
            payment,
        })
    }

    /// Records what `before` prepared, at the board the search's line returned to.
    pub(crate) fn after(&mut self, game: &Game, cancelled: Option<Cancelled>) {
        if let Some(cancelled) = cancelled {
            let board_after = board_hash(&game.state);
            self.record_cancel(
                game,
                board_after,
                cancelled.source,
                cancelled.name,
                cancelled.payment,
            );
        }
    }

    /// Keeps `name`'s casts and activations out of the offers at the game's present board, as a cancel there would.
    /// For tests that need a guarded position without playing the cancel out.
    #[doc(hidden)]
    pub fn ban(&mut self, game: &Game, name: &'static str) {
        let board = board_hash(&game.state);
        self.record_cancel(game, board, None, name, false);
    }

    /// Moves the guard from the real game's boards to a world's (`boards`: each real board's hash and the same board's in
    /// the world, as `search::world_boards` pairs them): its cancellations, and the board an action in progress began
    /// on, which a take-back in the world returns to as the world's board.
    pub fn rekey(&mut self, boards: &[(u64, u64)]) {
        for &(from, to) in boards {
            if from == to {
                continue;
            }
            if let Some(at) = self.cancelled.iter().position(|(hash, _)| *hash == from) {
                let (_, names) = self.cancelled.remove(at);
                match self.cancelled.iter_mut().find(|(hash, _)| *hash == to) {
                    Some((_, held)) => {
                        for name in names {
                            if !held.contains(&name) {
                                held.push(name);
                            }
                        }
                    }
                    None => self.cancelled.push((to, names)),
                }
            }
        }
        if let Some((hash, _, _)) = self.pending.as_mut()
            && let Some(&(_, to)) = boards.iter().find(|(from, _)| *from == *hash)
        {
            *hash = to;
        }
    }

    /// The guard as it acts in a game whose boards a line can return to are `boards` (`search::world_boards`, one
    /// game's side): each board hash by its place there, and any other hash as `None`, a board the game cannot come
    /// back to, which the guard then never matches. Two guards with the same canonical form act the same in their
    /// games (`search::ReuseCheck`): a hash only ever meets the board the game is on.
    pub(crate) fn canonical(&self, boards: &[u64]) -> Canonical {
        let place = |hash: u64| boards.iter().position(|b| *b == hash);
        Canonical {
            cancelled: self
                .cancelled
                .iter()
                .filter_map(|(hash, names)| place(*hash).map(|at| (at, names.clone())))
                .collect(),
            pending: self.pending.map(|(hash, source, name)| (place(hash), source, name)),
            resolution: self.resolution.clone(),
            casting: self.casting,
            turn_cancelled: self.turn_cancelled.clone(),
            circling: self.circling.clone(),
        }
    }

    /// Keeps `ability` out of the offers until the turn changes: it goes round in circles (`Repeats`).
    pub(crate) fn note_circling(&mut self, turn: u32, ability: Ability) {
        match &mut self.circling {
            Some((held, abilities)) if *held == turn => {
                if !abilities.contains(&ability) {
                    abilities.push(ability);
                }
            }
            _ => self.circling = Some((turn, vec![ability])),
        }
    }

    /// Whether an answer begins an action whose board a later cancel would need.
    fn stores_action(request: &Request, answer: &Answer) -> bool {
        match (&request.kind, answer) {
            (RequestKind::Priority { .. }, Answer::Act(a)) => {
                matches!(a.kind, ActionKind::CastSpell | ActionKind::ActivateAbility)
            }
            (RequestKind::ChooseCards { purpose, .. }, Answer::Cards(cards)) => {
                is_cast(*purpose) && !cards.is_empty()
            }
            _ => false,
        }
    }

    fn note_action(&mut self, game: &Game, board: u64, request: &Request, answer: &Answer) {
        let (source, name) = match (&request.kind, answer) {
            (RequestKind::Priority { .. }, Answer::Act(a))
                if matches!(a.kind, ActionKind::CastSpell | ActionKind::ActivateAbility) =>
            {
                (a.source, a.source.map(|source| game.name(source)))
            }
            (
                RequestKind::ChooseCards {
                    purpose, source, ..
                },
                Answer::Cards(cards),
            ) if is_cast(*purpose) => (Some(*source), cards.first().map(|&card| game.name(card))),
            _ => (None, None),
        };
        if let Some(name) = name {
            self.pending = Some((board, source, name));
        }
    }

    fn note_cancel(&mut self, game: &Game, board: u64, request: &Request, answer: &Answer) {
        if !cancels(answer) {
            return;
        }
        // The board before the action that was cancelled, not the board mid-cast (the spell is on the stack there).
        let pending = self.pending.take();
        let (board, source, name) = match pending {
            Some((board, source, name)) => (board, source, name),
            None => {
                let Some((source, name)) = self.cancelled_action(game, request) else {
                    return;
                };
                (board, source, name)
            }
        };
        self.record_cancel(
            game,
            board,
            source,
            name,
            matches!(answer, Answer::Act(a) if a.kind == ActionKind::CancelCasting),
        );
    }

    /// What a cancel cancels where nothing is pending: at priority the card chosen there, everywhere else the request's
    /// source (a copy being cast, a spell's target choice, or a payment's own source).
    fn cancelled_action(
        &self,
        game: &Game,
        request: &Request,
    ) -> Option<(Option<ObjectId>, &'static str)> {
        let source = request_source(request);
        let name = if matches!(request.kind, RequestKind::Priority { .. }) {
            self.casting
                .or_else(|| source.map(|source| game.name(source)))
        } else {
            source.map(|source| game.name(source)).or(self.casting)
        }?;
        Some((source, name))
    }

    fn note_choice(&mut self, game: &Game, request: &Request, answer: &Answer) {
        if matches!(answer, Answer::Act(a) if a.kind == ActionKind::PlayLand) {
            // A new land can pay what was not payable a moment ago.
            self.turn_cancelled = None;
        }
        if let RequestKind::Priority { .. } = request.kind {
            self.casting = match answer {
                Answer::Act(a)
                    if matches!(a.kind, ActionKind::CastSpell | ActionKind::ActivateAbility) =>
                {
                    a.source.map(|s| game.name(s))
                }
                _ => None,
            };
        }
    }

    /// Keeps a cancelled action out of the offers at its board, and a cancelled cast out of its ability's offers
    /// until priority returns. A payment cancelled for want of mana is kept out until the turn changes or a land is
    /// played.
    fn record_cancel(
        &mut self,
        game: &Game,
        board: u64,
        source: Option<ObjectId>,
        name: &'static str,
        payment: bool,
    ) {
        match self.cancelled.iter_mut().find(|(hash, _)| *hash == board) {
            Some((_, names)) => {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            None => self.cancelled.push((board, vec![name])),
        }
        if let Some(source) = source {
            let turn = game.state.turn.number;
            match &mut self.resolution {
                Some((held, names, held_turn)) if *held == source && *held_turn == turn => {
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
                _ => self.resolution = Some((source, vec![name], turn)),
            }
        }
        if payment {
            let turn = game.state.turn.number;
            match &mut self.turn_cancelled {
                Some((held, names)) if *held == turn => {
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
                _ => self.turn_cancelled = Some((turn, vec![name])),
            }
        }
    }
}

/// An activated ability: its source, and which of the source's it is (`ActionOption::index`).
pub(crate) type Ability = (ObjectId, u8);

fn ability_of(kind: ActionKind, source: Option<ObjectId>, index: u8) -> Option<Ability> {
    source.filter(|_| kind == ActionKind::ActivateAbility).map(|source| (source, index))
}

/// How many times a seat may make one activation in one position in a turn. More than one: a policy that samples can come
/// back to a position by chance and leave it another way.
const ROUNDS: u32 = 2;

/// The activations a seat has made this turn, each with the position it was made in, for one that keeps leading back to
/// where it was: Lightning Greaves ("Equip {0}") moved to one creature, then another, then the first. The network answers
/// each position on its own, so it makes the same choice there every time, and the turn never ends. A loop that gains
/// something each round (life, mana, a counter, a token) never comes back to the same position, so it is never counted.
///
/// Only the real game's answers are counted (`crate::net::Payment`), not a search's lines, which end on their own. An entry
/// for each position an activation was made in, all dropped when the turn changes.
#[derive(Clone, Debug, Default)]
pub(crate) struct Repeats {
    turn: u32,
    made: HashMap<u64, u32>,
}

/// An activation decided on: its ability, and a hash of it with the position it is made in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Activation {
    turn: u32,
    ability: Ability,
    key: u64,
}

impl Activation {
    /// The activation `answer` makes of `request` in `game`, which still stands where it was asked, as the seat of `knowledge`
    /// sees it in `mode`.
    pub(crate) fn of(game: &Game, knowledge: &Knowledge, mode: InfoMode, request: &Request, answer: &Answer) -> Option<Activation> {
        let (RequestKind::Priority { .. }, Answer::Act(action)) = (&request.kind, answer) else {
            return None;
        };
        let ability = ability_of(action.kind, action.source, action.index)?;
        let mut h = foldhash::fast::FixedState::with_seed(2).build_hasher();
        (position_hash(game, knowledge, mode), action).hash(&mut h);
        Some(Activation { turn: game.state.turn.number, ability, key: h.finish() })
    }
}

impl Repeats {
    /// Counts an activation made. One made in the same position for the `ROUNDS`th time this turn is of an ability that
    /// goes round in circles: `guard` stops offering it.
    pub(crate) fn note(&mut self, made: Activation, guard: &mut CancelGuard) {
        if self.turn != made.turn {
            *self = Repeats { turn: made.turn, made: HashMap::new() };
        }
        let times = self.made.entry(made.key).or_default();
        *times += 1;
        if *times >= ROUNDS {
            guard.note_circling(made.turn, made.ability);
        }
    }
}

/// A hash of the position as the seat of `knowledge` would tell it from another, in `mode`. `board_hash` tells an Equipment
/// attached again from the same one attached there before, by its new timestamp (CR 613.7e) and by the ability that left the
/// stack: this leaves out the timestamps of objects and effects, and the objects that are in no zone. Of a card the seat can't
/// see it has only that it is there, and what the seat knows of it (`Knowledge`), so that what the seat is offered never turns
/// on hidden cards; `InfoMode::Full` sees them all. The history and the random numbers to come are no part of it: an
/// activation whose only gain is there (a coin flip lost, a count of what happened this turn) is made `ROUNDS` times.
fn position_hash(game: &Game, knowledge: &Knowledge, mode: InfoMode) -> u64 {
    let state = &game.state;
    let seat = knowledge.seat();
    let full = mode == InfoMode::Full;
    let visible = if full { HashSet::new() } else { observable(game, seat, &HashSet::new()) };
    let mut h = foldhash::fast::FixedState::with_seed(3).build_hasher();
    (&state.players, &state.restricted_mana, &state.mana_from, &state.noted, &state.turn, &state.phase_schedule).hash(&mut h);
    for zone in &state.zones {
        zone.len().hash(&mut h);
        let mut known: Vec<(CardId, Option<usize>)> = Vec::new();
        for (place, &id) in zone.iter().enumerate() {
            let object = state.obj(id);
            // Where a card is among the others says something only in a library.
            let place = object.zone.is(ZoneKind::Library).then_some(place);
            if full || visible.contains(&id) {
                let mut object = object.clone();
                object.timestamp = 0;
                if !full && !knows_face(game, seat, id) {
                    object.card = CardId(0);
                    object.copy = None;
                }
                (id, place, object).hash(&mut h);
            } else if let Some(placed) = knowledge.knows(id) {
                known.push((front(game, object.card), place.filter(|_| placed)));
            }
        }
        known.sort();
        known.hash(&mut h);
    }
    for effect in &state.effects {
        let mut effect = effect.clone();
        effect.timestamp = 0;
        effect.hash(&mut h);
    }
    (&state.stack, &state.triggers, &state.delayed, &state.permissions).hash(&mut h);
    (&state.attackers, &state.blocks, &state.blockers, &state.extra_turns, &state.pairs, &state.merged_objects).hash(&mut h);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item() -> StackItem {
        StackItem { chosen: None, event_amount: None,
            kind: StackKind::Spell,
            object: ObjectId(1),
            ability: AbilityRef {
                card: CardId(0),
                index: 0,
            },
            controller: PlayerId(0),
            inline_targets: [Target::None; 16],
            target_count: 0,
            inline_spec_of: [0; 16],
            x: 0,
            kicked: 0,
            counted: 0,
            paid: 0,
            way: 0,
            modes: 0,
            choice: 0,
            subject: Target::None,
            data: [0; 2],
            members: Default::default(),
            serial: 0,
            gift: None,
            shares: StackItem::NO_SHARES, slot_players: StackItem::NO_SHARES,
            opponent_choosing: None, target_check: Default::default(),
            spill: 0,
            exile_instead: ExileInsteads::NONE,
            flashback: false,
            attacking: false,
            since: 0, tapped_since: 0,
            copied: false,
            cast_known: u32::MAX,
            acquired: Acquired::OWN,
            instance: AbilityAcquisition::OWN,
            words: Words::NONE,
        }
    }

    static A: CardDef = CardDef {
        name: "Guard Test A",
        types: TypeSet::of(&[CardType::Artifact]),
        ..CardDef::BLANK
    };
    static B: CardDef = CardDef {
        name: "Guard Test B",
        types: TypeSet::of(&[CardType::Artifact]),
        ..CardDef::BLANK
    };

    fn game() -> (Game, ObjectId, ObjectId) {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&A, &B])));
        let mut game = Game::new(
            table,
            &Setup {
                decks: vec![Vec::new(), Vec::new()],
                ..Default::default()
            },
        );
        let put = |game: &mut Game, def: &'static CardDef| {
            let id =
                game.state
                    .push_obj(Obj::new(table.id_of(def), PlayerId(0), Zone::BATTLEFIELD));
            game.state.zone_push(Zone::BATTLEFIELD, id);
            id
        };
        let a = put(&mut game, &A);
        let b = put(&mut game, &B);
        game.state.see_statics();
        (game, a, b)
    }

    fn option(kind: ActionKind, source: ObjectId) -> ActionOption {
        ActionOption {
            source: Some(source),
            ..ActionOption::simple(kind)
        }
    }

    /// The AI's cancel guard hashes the board, not the append-only history a cast or an activation adds: a cancelled
    /// action's undo can leave that history behind without changing what is on the board.
    #[test]
    fn board_hash_leaves_out_append_only_history() {
        let mut s = GameState::new(2, 1);
        let before = board_hash(&s);
        s.members.push(ObjectId(1));
        s.left_stack.push(item());
        s.unsettled = true;
        assert_eq!(board_hash(&s), before, "history is not the board");
        s.players[0].life -= 1;
        assert_ne!(board_hash(&s), before, "a changed player is the board");
    }

    /// A world's deal changes the hash of every board the guard names, not only the root's: the board an action in
    /// progress began on is moved too, so a take-back inside the world is recognised there.
    #[test]
    fn rekeying_moves_the_cancellations_and_the_board_an_action_began_on() {
        let mut guard = CancelGuard::default();
        guard.cancelled = vec![(1, vec!["Guard Test A"])];
        guard.pending = Some((2, None, "Guard Test B"));
        guard.rekey(&[(1, 10), (2, 20)]);
        assert_eq!(guard.cancelled, vec![(10, vec!["Guard Test A"])]);
        assert_eq!(guard.pending, Some((20, None, "Guard Test B")));
    }

    /// A cancel chosen inside a search's line is recorded at the board the undo returns to, not at the board the
    /// action was begun on: that is the board a later request in the line will see.
    #[test]
    fn a_cancel_in_a_line_is_recorded_at_the_board_it_returns_to() {
        let (mut game, a, b) = game();
        let before = board_hash(&game.state);
        let request = Request {
            id: 1,
            player: PlayerId(0),
            kind: RequestKind::Priority {
                options: vec![
                    option(ActionKind::ActivateAbility, a),
                    option(ActionKind::ActivateAbility, b),
                ],
            },
            may_cancel: false,
            words: None,
        };
        let mut guard = CancelGuard::default();
        guard.pending = Some((before, Some(a), "Guard Test A"));
        let cancelled = guard.before(&game, &request, &Answer::Cancel);
        // The undo returns to a board that differs from the one the action was begun on.
        game.state.players[0].life -= 1;
        let after = board_hash(&game.state);
        guard.after(&game, cancelled);
        let RequestKind::Priority { options } = guard.filtered_at(&game, &request, after).kind
        else {
            panic!("a priority")
        };
        assert_eq!(
            options.iter().filter_map(|o| o.source).collect::<Vec<_>>(),
            vec![b],
            "the action given up is filtered"
        );
        let RequestKind::Priority { options } = guard.filtered_at(&game, &request, before).kind
        else {
            panic!("a priority")
        };
        assert_eq!(
            options.len(),
            2,
            "the board it was begun on does not filter it"
        );
    }

    fn declaration(eligible: Vec<ObjectId>, requirements: AttackRules, costs: Vec<AttackCost>) -> Request {
        let players = vec![PlayerId(1), PlayerId(2)];
        let kind = RequestKind::DeclareAttackers { eligible, players, planeswalkers: vec![], battles: vec![], requirements, costs, can_pay: 0, can_pay_total: AttackMana::default() };
        Request { id: 1, player: PlayerId(0), kind, may_cancel: false, words: None }
    }

    fn tax(attacker: ObjectId, player: u8, generic: u32) -> AttackCost {
        AttackCost { attacker, target: Target::Player(PlayerId(player)), cost: ManaCost { generic, ..ManaCost::ZERO }, source: ObjectId(9), contains_x: false }
    }

    /// Whether the seat may declare `attacks` of what it is asked again (`without_costs`).
    fn declares(asked: &Request, attacks: &[(ObjectId, Target)]) -> bool {
        let RequestKind::DeclareAttackers { eligible, players, requirements, costs, .. } = &asked.kind else { panic!("attackers") };
        requirements.judge(eligible, &attack_targets(players, &[], &[]), costs, attacks, false).complete
    }

    /// A creature that must attack, with attacking one player costing {2} and another nothing (CR 508.1d): after a payment
    /// given up only the free attack is left, and it is still compulsory. With a price on both it may stay home.
    #[test]
    fn a_declaration_asked_again_keeps_its_free_attacks_and_its_requirements() {
        let a = ObjectId(1);
        let (one, two) = (Target::Player(PlayerId(1)), Target::Player(PlayerId(2)));
        let must = |most| AttackRules { required: vec![RequiredAttack { attacker: a, aim: AttackAim::Anything }], most, taken_back: true, ..AttackRules::default() };
        let asked = without_costs(&declaration(vec![a], must(1), vec![tax(a, 1, 2)])).expect("asked again");
        assert!(declares(&asked, &[(a, two)]) && !declares(&asked, &[(a, one)]) && !declares(&asked, &[]));
        let asked = without_costs(&declaration(vec![a], must(0), vec![tax(a, 1, 2), tax(a, 2, 3)])).expect("asked again");
        assert!(declares(&asked, &[]) && !declares(&asked, &[(a, one)]) && !declares(&asked, &[(a, two)]));
        let first = declaration(vec![a], AttackRules { taken_back: false, ..must(1) }, vec![tax(a, 1, 2)]);
        assert!(without_costs(&first).is_none(), "the first time it is asked, every attack is offered");
    }

    /// Every creature of a group another player chose attacks (Master Warcraft): where each of its attacks costs something, all
    /// stay offered, as nothing else is legal; where it may attack for nothing, only that is.
    #[test]
    fn a_group_chosen_by_another_player_that_cannot_attack_for_nothing_is_still_asked_whole() {
        let a = ObjectId(1);
        let (one, two) = (Target::Player(PlayerId(1)), Target::Player(PlayerId(2)));
        let rules = || {
            let rules = AttackRules { taken_back: true, chosen_by: Some(PlayerId(1)), ..AttackRules::default() };
            rules.for_the_group(&[a], vec![(a, one)])
        };
        let priced = declaration(vec![a], rules(), vec![tax(a, 1, 2), tax(a, 2, 2)]);
        assert!(!declares(&priced, &[]) && declares(&priced, &[(a, one)]));
        assert!(without_costs(&priced).is_none());
        let asked = without_costs(&declaration(vec![a], rules(), vec![tax(a, 1, 2)])).expect("asked again");
        assert!(declares(&asked, &[(a, two)]) && !declares(&asked, &[(a, one)]));
    }

    /// The position an activation is counted in has what a repeat can gain that is no life or card: mana, a mark on a permanent,
    /// an ability used this turn, an ability waiting, a pairing, a block. A new timestamp is no gain.
    #[test]
    fn a_gain_makes_another_position_and_a_timestamp_does_not() {
        let (mut game, a, b) = game();
        let knowledge = Knowledge::new(PlayerId(0));
        let position = |game: &Game| position_hash(game, &knowledge, InfoMode::Hidden);
        let before = position(&game);
        game.state.objects[a.index()].timestamp += 5;
        assert_eq!(position(&game), before);
        let gains: [fn(&mut GameState, ObjectId, ObjectId); 7] = [
            |s, _, _| s.players[0].pool.0[0] += 1,
            |s, a, _| s.objects[a.index()].marks.monstrous = true,
            |s, a, _| s.objects[a.index()].activated_mask = 1,
            |s, a, b| s.objects[a.index()].attached_to = Some(b),
            |s, _, _| s.stack.push(item()),
            |s, a, b| s.pairs.push([a, b]),
            |s, a, _| s.blockers.push(a),
        ];
        for (i, gain) in gains.iter().enumerate() {
            let kept = game.state.clone();
            gain(&mut game.state, a, b);
            assert_ne!(position(&game), before, "gain {i}");
            game.state = kept;
        }
    }

    /// The position is the seat's: another order of a library or another card in an opponent's hand is no other position to a
    /// seat that can't see it, and is one in `Full` mode, or where the seat knows the card's place.
    #[test]
    fn a_change_the_seat_cannot_see_makes_no_other_position() {
        let (mut game, a, b) = game();
        let (a, b) = (game.state.obj(a).card, game.state.obj(b).card);
        let mut put = |card: CardId, zone: Zone| {
            let id = game.state.push_obj(Obj::new(card, zone.player, zone));
            game.state.zone_push(zone, id);
            id
        };
        let (me, them) = (PlayerId(0), PlayerId(1));
        let mine = [put(a, Zone::library(me)), put(b, Zone::library(me))];
        let theirs = [put(a, Zone::library(them)), put(b, Zone::library(them))];
        let held = put(a, Zone::hand(them));
        let own = put(a, Zone::hand(me));
        let nothing = Knowledge::new(me);
        let all = |game: &Game, k: &Knowledge| [InfoMode::Hidden, InfoMode::Decklist, InfoMode::Full].map(|mode| position_hash(game, k, mode));
        let before = all(&game, &nothing);
        let mut knows = Knowledge::new(me);
        knows.learn(&game, theirs[0]);
        let known = all(&game, &knows);
        assert_ne!(known[0], before[0], "what the seat learnt is another position");
        let players = game.state.players.len();
        for (library, [first, second]) in [(Zone::library(me), mine), (Zone::library(them), theirs)] {
            game.state.zones[library.slot(players)] = vec![second, first];
            let after = all(&game, &nothing);
            assert_eq!(after[..2], before[..2], "a library turned round");
            assert_ne!(after[2], before[2]);
            assert_eq!(all(&game, &knows)[0] == known[0], library == Zone::library(me), "the place of a card the seat knows");
            game.state.zones[library.slot(players)] = vec![first, second];
        }
        game.state.objects[held.index()].card = b;
        assert_eq!(all(&game, &nothing)[..2], before[..2], "another card in an opponent's hand");
        game.state.objects[own.index()].card = b;
        assert_ne!(all(&game, &nothing)[0], before[0], "another card in the seat's own hand");
    }
}
