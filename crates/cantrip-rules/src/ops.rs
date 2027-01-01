//! The operations everything else is built from: zone changes, draws, damage, life, counters. Each is one rules
//! procedure, each writes through the journal, and each announces what it did.

use cantrip_api::*;
use cantrip_state::{ChoiceRecord, Choices, ContinuousEffect, Entered, Kept, PendingTrigger, TokenFaces};

use crate::layers::{self, live};
use crate::takeback::{self, Rule};
use crate::replace::{Doing, NewToken};
use crate::timestamp_order::{self, Receiving};
use crate::{Cx, R, counters, replace, settle};

/// A player commits a crime (CR 700.13) as they cast a spell, activate an ability or put a triggered ability on the stack
/// that targets at least one opponent; at least one permanent, spell or ability an opponent controls; and/or at least one
/// card in an opponent's graveyard: called by those three procedures, once each with the targets chosen, after their
/// `BecameTarget` events. One crime is recorded however many targets qualify. Each target is judged as it is now, as the
/// object becomes cast, activated or put on the stack; a permanent a cost took away is judged by its row as it left. A
/// card in exile, a hand or a library is no crime, nor is anything of the player's own.
pub(crate) fn commit_crime(cx: &mut Cx, player: PlayerId, by: ObjectId, targets: &[Target]) {
    let s = cx.s();
    let opponent = |p: PlayerId| p != player && s.opponents(player).any(|o| o == p);
    let crime = targets.iter().any(|&t| match t {
        Target::Player(p) => opponent(p),
        Target::Object(id) => {
            let o = s.obj(id);
            match o.zone.kind() {
                ZoneKind::Battlefield | ZoneKind::Stack => opponent(o.controller),
                ZoneKind::Graveyard => opponent(o.zone.player),
                _ => false,
            }
        }
        Target::Ability(serial) => s.stack.iter().any(|i| i.serial == serial && i.kind != StackKind::Spell && opponent(i.controller)),
        Target::None => false,
    });
    if crime {
        cx.emit(Event::CrimeCommitted { player, by });
    }
}

/// Each object or player among `targets` becomes a target of `by` (CR 601.2c, 602.2b, 603.3d), once: one chosen for several
/// instances of the word "target" (CR 115.3) becomes the target of that spell or ability once, not once per instance, so a
/// ward or "whenever this becomes the target" ability triggers once for it. Called as a spell is cast, an ability activated
/// or put on the stack, a copy put on the stack (CR 707.10) and targets changed or chosen anew (CR 115.7), with that
/// procedure's targets; an empty slot (`Target::None`) is no target. `item` is the spell or ability on the stack: each event
/// names it by its stack serial as well as its object, so "that spell or ability" is that very item (CR 702.21a), and says what
/// permanent the target was and whose. The targets of one such procedure become targets together: a "one or more" ability
/// triggers once for them (CR 603.2c, `AbilityDef::once_per_batch`), and one about each of them once for each.
pub(crate) fn became_targets(cx: &mut Cx, targets: impl IntoIterator<Item = Target>, item: &StackItem) {
    let (by, controller, ability, serial) = (item.object, item.controller, item.kind != StackKind::Spell, item.serial);
    let mut became: Vec<Event> = Vec::new();
    for target in targets {
        if target == Target::None || became.iter().any(|e| matches!(*e, Event::BecameTarget { target: seen, .. } if seen == target)) {
            continue;
        }
        let (types, whose) = match target {
            Target::Object(id) if cx.s().obj(id).zone.is(ZoneKind::Battlefield) => (cx.chars(id).types, Some(cx.controller(id))),
            _ => (TypeSet::NONE, None),
        };
        became.push(Event::BecameTarget { target, by, controller, ability, serial, types, whose });
    }
    emit_together(cx, &became);
}

/// `became_targets` of the targets announced as a spell is cast, an ability activated or a triggered one put on the stack (CR 601.2c,
/// 602.2b, 603.3d), and its player's choosing them (`targets_chosen`), unless the game chose every one of them (`TargetSpec::at_random`).
pub(crate) fn announced_targets(cx: &mut Cx, targets: impl IntoIterator<Item = Target>, item: &StackItem) {
    became_targets(cx, targets, item);
    if !crate::settle::listened(cx, &cx.cards().targets_chosen) {
        return;
    }
    let s = cx.s();
    let by_a_player = |(slot, &t): (usize, &Target)| {
        t != Target::None && crate::resolve::slot_spec(cx.cards(), s, item, slot).is_none_or(|(spec, _)| !spec.at_random)
    };
    if s.targets(item).iter().enumerate().any(by_a_player) {
        targets_chosen(cx, item);
    }
}

/// A player chose targets for the spell or ability `item` is, which became its targets just now (`Event::TargetsChosen`): emitted,
/// and recorded, only while an ability in the game could trigger on it (`listened`). `became_targets` alone is for targets no
/// player chose.
pub(crate) fn targets_chosen(cx: &mut Cx, item: &StackItem) {
    if crate::settle::listened(cx, &cx.cards().targets_chosen) {
        cx.emit(Event::TargetsChosen { by: item.object, ability: item.kind != StackKind::Spell, serial: item.serial });
    }
}

/// One object about to move, and how it arrives if it is entering the battlefield.
#[derive(Clone, Copy, Default)]
pub enum PutBy {
    /// The player performing this action or resolving effect, if any.
    #[default]
    Current,
    Player(PlayerId),
    /// A rules-created action without a player; never inherit an enclosing spell's player.
    Rules,
}

impl PutBy {
    fn player(self, cx: &Cx) -> Option<PlayerId> {
        match self { Self::Current => cx.acting_player(), Self::Player(p) => Some(p), Self::Rules => None }
    }
}

#[derive(Clone, Copy)]
pub struct Moving {
    pub id: ObjectId,
    pub to: Zone,
    pub entering: Option<Entering>,
    /// What the instruction putting it onto the battlefield says it attacks as it enters, if it says it enters attacking (CR
    /// 508.4). A replacement that has it enter attacking besides names nothing, and changes nothing of that (CR 508.4e).
    pub attacking: Option<Target>,
    pub put_by: PutBy,
    /// Why this move happens when it is not why the rest of the batch does: a sacrifice and a return made at once (CR 101.4).
    pub reason: Option<ZoneReason>,
    /// The instruction moving it is the one that reveals it ("reveal it and put it into your hand", CR 701.20a): it is a
    /// card all players can see as it moves (`seen_by_all`). Set by the reveal-and-move verbs, never by a move that is not
    /// about the revealed card (a later draw).
    pub revealed: bool,
    /// It is discarded to pay a cost that specifies a characteristic of it (`ZoneChange::pays_characteristic`, CR 701.9c).
    pub pays_characteristic: bool,
    /// It is discarded to pay the cost of its cycling ability (`ZoneChange::cycled`, CR 702.29a): set by `cycle`.
    pub cycled: bool,
    /// A spell leaving the stack, its own replacements of that move (`ZoneChange::flashback`, `ZoneChange::exile_instead`):
    /// set by the spell's leaving (`resolve::leave_stack`, `resolve::send_spell`).
    pub flashback: bool,
    pub exile_instead: ExileInsteads,
    /// A spell countered by an instruction that puts it elsewhere instead of its owner's graveyard (`ZoneChange::countered_to`):
    /// set by `resolve::counter_to` and `resolve::counter_onto_battlefield`, whose move is to the graveyard.
    pub countered_to: Option<CounteredTo>,
    /// A spell resolving, the rules' own "instead of putting it into its owner's graveyard as it resolves" that it is subject
    /// to (`ZoneChange::adventure`, `omen`, `rebound`): set by `resolve::leave_stack`.
    pub adventure: bool,
    pub omen: bool,
    pub rebound: bool,
    /// The move is a destruction a regeneration shield may replace (`ZoneChange::destroy`): lethal damage's (CR 704.5g-h).
    /// A move made for `ZoneReason::Destroy` is one whatever this says.
    pub destroy: bool,
    /// Set only by the unattached-Aura SBA (CR 704.5m), for the old enchanted permanent that already left (400.7f).
    pub aura_host_left: Option<ObjectId>,
    /// It is exiled face down (`exile_face_down`): it has no characteristics as it is put there (CR 406.3).
    pub face_down: bool,
}

impl Moving {
    pub fn to(id: ObjectId, to: Zone) -> Moving {
        Moving { id, to, entering: None, attacking: None, put_by: PutBy::Current, reason: None, revealed: false, pays_characteristic: false, cycled: false, flashback: false, exile_instead: ExileInsteads::NONE, countered_to: None, adventure: false, omen: false, rebound: false, destroy: false, aura_host_left: None, face_down: false }
    }
}

/// One move of a `move_together`, worked out before any of them is made (CR 614.12, 101.4): where it goes once every
/// replacement has applied, the new object it arrives as, and the permanent's last-known information if it is leaving.
struct Plan {
    /// With the permanent it enters as, if it does (`arrive`), as the replacements left its entry.
    m: Moving,
    reason: ZoneReason,
    old: Obj,
    from: Zone,
    to: Zone,
    requested_to: Zone,
    change: ZoneChange,
    madness: Option<Madness>,
    /// The object it arrives as anywhere else, and the counters a replacement gave it there (CR 122.6).
    new: Obj,
    last_known: LastKnown,
    /// Every player could see it as it moved (`seen_by_all`), for a move into a hand or a library (CR 603.10a).
    seen_by_all: bool,
    /// A merged permanent leaving the battlefield (CR 731.3): each of its components, and the move of its card components if it
    /// is a token, which replacement effects for cards alone apply to as well (CR 731.3e).
    components: Option<(Vec<crate::merge::Component>, Option<ZoneChange>)>,
    /// The counters on it remain on what it becomes (`counters::remain`), and on each of its components' objects.
    counters_remain: bool,
    /// Its place among the moves in the order of the timestamps they receive (CR 613.7m).
    rank: usize,
}

/// Whether every player can see `id` as it moves now (CR 603.10a: "an object that all players can see"), the instruction
/// moving it revealing it if `revealed_by_move`: "reveal it and put it into your hand" (`Moving::revealed`, the
/// reveal-and-move verbs), "reveal it and shuffle it into its owner's library instead" (`ZoneChange::reveal`). An object in
/// a public zone can be seen by all (CR 400.2), and one exiled face up, or face down where every player in the game may
/// look at it (CR 406.3). A card in a hand or a library can be only while a reveal of it is in effect (CR 701.20a) - not
/// because it was revealed once, which ended (the history's `Event::Revealed` is what was shown, not what is). An effect's
/// reveal lasts only through the instruction about the card it revealed: the move that instruction makes is marked, and a
/// later one in the same effect (a draw that takes it) is not. Otherwise: the cost or announcement of a spell or activated ability
/// still on the stack revealed it (behold, splice); or its revealing triggered an ability that has not yet left the stack
/// (miracle, CR 702.94a). The card an ability is activated from in a hidden zone is revealed by the activation alone, one
/// event (CR 602.2a, `Event::Revealed`), and is not kept revealed while the ability is on the stack (RX-7,
/// `docs/rules-exceptions.md`), but by a forecast ability for the rest of the upkeep (CR 702.57b, `hand_visibility`).
/// A continuous library-top reveal is derived through `library_visibility`, including the announcement barrier of CR 401.5.
pub(crate) fn seen_by_all(cx: &Cx, id: ObjectId, revealed_by_move: bool) -> bool {
    seen_by_all_in(cx.g, id, revealed_by_move)
}

/// Open effect reveals in the active frames. Scope markers live in the same replayed history as their reveal; an
/// abandoned or rolled-back frame cannot leave one open. A card that moved, or that a shuffle or a reordering renewed, is
/// a new object (CR 400.7, 701.20d): its old identity, left in the list, is in no hand or library and is never shown.
pub(crate) fn effect_reveals(g: &crate::Game) -> Vec<ObjectId> {
    let Some(start) = g.state.agenda.iter().filter_map(|frame| frame.effect_reveal_start.map(|start| start as usize)).min() else { return Vec::new() };
    let mut open = Vec::new();
    for record in g.log.iter().skip(start) {
        match record.event {
            Event::EffectRevealScope { card, open: true } => open.push(card),
            Event::EffectRevealScope { card, open: false } => {
                if let Some(at) = open.iter().rposition(|&id| id == card) { open.remove(at); }
            }
            Event::Shuffled { player, .. } => open.retain(|&id| g.state.obj(id).zone != Zone::library(player)),
            _ => {}
        }
    }
    open
}

/// The cards in a hand or a library that a reveal in effect shows every player now (`seen_by_all`): those the cost or
/// announcement of a spell or an activated ability still on the stack revealed (behold, splice), and those whose revealing
/// triggered an ability not yet off the stack (CR 701.20a). Not the card an ability was activated from there: its reveal is
/// the activation's one event (CR 602.2a, RX-7). What a seat may see
/// (`cantrip_engine::visibility::observable`) holds them.
pub(crate) fn revealed_in_hidden_zones(g: &crate::Game) -> Vec<ObjectId> {
    let s = &g.state;
    let mut candidates: Vec<ObjectId> = Vec::new();
    for item in &s.stack {
        candidates.push(item.object);
        candidates.extend_from_slice(s.members(item.members));
    }
    candidates.extend(s.triggers.iter().map(|t| t.source));
    // The card the first draw of a turn revealed is what the ability it triggered is about, not its source.
    candidates.extend(s.stack.iter().filter(|i| i.kind == StackKind::Triggered).filter_map(|i| i.subject.object()));
    candidates.extend(s.triggers.iter().filter_map(|t| t.subject.object()));
    candidates.extend(effect_reveals(g));
    let mut out: Vec<ObjectId> = Vec::new();
    for id in candidates {
        let zone = s.obj(id).zone;
        if (zone.is(ZoneKind::Hand) || zone.is(ZoneKind::Library)) && !out.contains(&id) && seen_by_all_in(g, id, false) {
            out.push(id);
        }
    }
    out
}

/// `seen_by_all`, of a game not running a frame (`revealed_in_hidden_zones`, `Query::seen_by_all`).
pub(crate) fn seen_by_all_in(g: &crate::Game, id: ObjectId, revealed_by_move: bool) -> bool {
    let s = &g.state;
    let o = s.obj(id);
    match o.zone.kind() {
        ZoneKind::Battlefield | ZoneKind::Graveyard | ZoneKind::Stack | ZoneKind::Command => true,
        ZoneKind::Exile => !o.face_down || s.apnap().all(|p| o.seen_by & (1 << p.0) != 0),
        ZoneKind::Hand | ZoneKind::Library => {
            revealed_by_move
                || effect_reveals(g).contains(&id)
                || (o.zone.is(ZoneKind::Library)
                    && crate::library_visibility::top(g, o.owner) == Some(id)
                    && crate::library_visibility::reveals(g, o.owner))
                || (o.zone.is(ZoneKind::Hand) && crate::hand_visibility::revealed(g, g.cards, &g.log, id))
                || s.stack.iter().any(|i| match i.kind {
                    // The cards its cost or announcement revealed are among the objects its cost chose (`StackItem::members`):
                    // a spell's spliced cards and those it beheld (CR 702.47a, 701.4a), revealed from its announcement
                    // until it leaves the stack (CR 701.20a) - while it is being cast (`being_cast`) and once it has become
                    // cast (`cast_known`, CR 601.2i). A copy of a spell or an ability was neither (CR 707.10), so it revealed
                    // nothing; a cast copy of a card was cast (CR 707.12). An activated ability's item is put on the stack
                    // as it is announced (CR 602.2a), and only a copy of one is `copied`. Its own source, activated from a
                    // hidden zone, is not among them: that reveal is the activation's event alone (RX-7).
                    StackKind::Spell => s.members(i.members).contains(&id) && (i.cast_known != u32::MAX || being_cast(g, i)),
                    StackKind::Activated => !i.copied && s.members(i.members).contains(&id),
                    // A copy (Strionic Resonator) was never triggered by the reveal (CR 707.10): only "that triggered
                    // ability" keeps the card revealed.
                    StackKind::Triggered => !i.copied && triggered_by_revealing(g.cards, i.ability, i.object, i.subject, id),
                })
                || s.triggers.iter().any(|t| triggered_by_revealing(g.cards, t.ability, t.source, t.subject, id))
        }
        // A card outside the game (CR 400.11) is seen by all only as the instruction bringing it in reveals it.
        ZoneKind::Sideboard => revealed_by_move,
        _ => false,
    }
}

/// Whether the spell `item` is being cast now, announced (CR 601.2a) and not yet cast (CR 601.2i): its card was moved to
/// the stack to be cast (`ZoneReason::Cast`) in the run of records just before the item was put there (`StackItem::since`),
/// which a copy of a spell, created on the stack (CR 707.10), never was. A cast given up is undone, item and all (CR 734.1).
fn being_cast(g: &crate::Game, item: &StackItem) -> bool {
    let log = &g.log;
    let end = (item.since as usize).min(log.len());
    let Some(last) = end.checked_sub(1) else { return false };
    let cause = log[last].cause;
    log[..end].iter().rev().take_while(|r| r.cause == cause).any(|r| {
        matches!(r.event, Event::ZoneChange { new, to, reason: ZoneReason::Cast, .. } if new == item.object && to.is(ZoneKind::Stack))
    })
}

/// Whether `ability`, of `source` and about `subject`, was triggered by revealing `card`, which stays revealed until the
/// ability leaves the stack, or isn't put on it the next time a player would receive priority (CR 701.20a). Two kinds are:
/// miracle's, by revealing its own card (CR 702.94a), and "whenever you reveal a [kind] card this way" beside "reveal the
/// first card you draw each turn" (`PlayRule::RevealFirstDraw`, or `MayRevealFirstDraw`, "you may"), an ability of a card with that rule that triggers on the
/// draw and is about the card drawn. No card's triggered ability listens for `Event::Revealed`
/// (`cantrip-cards/tests/no_reveal_triggers.rs` holds the card table to that). The first that does records what it was
/// triggered by and is asked of here.
fn triggered_by_revealing(cards: &CardTable, ability: AbilityRef, source: ObjectId, subject: Target, card: ObjectId) -> bool {
    if ability.is_miracle() {
        return source == card;
    }
    subject == Target::Object(card)
        && cards.any_play_rules
        && cards.get(ability.card).play_rules.iter().any(reveals_first_draw)
        && matches!(cards.ability(ability), AbilityDef::Triggered(t) if t.listens.intersects(EventMask::DREW))
}

/// Whether `rule` reveals the first card drawn, always, by choice or while a condition holds ("on each of your turns").
fn reveals_first_draw(rule: &PlayRule) -> bool {
    match rule {
        PlayRule::RevealFirstDraw | PlayRule::MayRevealFirstDraw => true,
        PlayRule::While(_, rules) => rules.iter().any(reveals_first_draw),
        _ => false,
    }
}

/// With `CANTRIP_VERIFY`: a card the resolving spell or ability revealed, put into a hand or a library by that resolution
/// with a move that is not marked revealed (`Moving::revealed`) and is no draw, is a reveal-and-move verb forgotten -
/// `reveal` then `return_to_hand` where the text is "reveal it and put it into your hand" (`Game::return_to_hand_revealed`)
/// - which would judge a card all players can see as hidden (CR 603.10a, 701.20a). Its history is the run of records the
/// resolution made (`Cx::cause`), an ability's earlier resolution cut off at its `Event::Resolved`.
pub(crate) fn verify_reveal_carried(cx: &Cx, id: ObjectId) {
    let Some(&cantrip_state::Frame { kind: cantrip_state::FrameKind::Resolve { .. }, .. }) = cx.s().agenda.get(cx.frame) else { return };
    let cause = cx.cause();
    for r in cx.g.log.iter().rev() {
        if r.cause != cause {
            return;
        }
        match r.event {
            Event::Revealed { card, .. } if card == id => panic!(
                "{} ({id:?}) was revealed by the effect putting it into a hand or a library, with a move not marked revealed: the \
                 instruction that reveals it moves it with a reveal-and-move verb (`Game::return_to_hand_revealed`, \
                 `move_together_revealed`, `bring_into_hand_revealed`, `discard_revealed`; CR 701.20a, 603.10a)",
                cx.g.name(id)
            ),
            Event::Resolved { source, ability, .. } if matches!(cause, Cause::Ability { source: s, ability: a, .. } if source == s && ability == a) => return,
            _ => {}
        }
    }
}

/// Moves objects at once (CR 400.7: each arrives as a new object). Leaves-the-battlefield abilities are judged on
/// the board as it was before any of them moved (CR 603.10a); everything else on the board after. A library is
/// entered on top; cards put into a graveyard together are in the order their owner arranges (CR 404.3,
/// `arrange_graveyards`). Returns the new objects, in order.
pub fn move_together(cx: &mut Cx, moves: &[Moving], reason: ZoneReason) -> Vec<ObjectId> {
    move_together_seen(cx, moves, reason).0
}

/// `move_together`, which also returns the objects, by their old ids, put into a hand or a library that every player could
/// see as they moved (`seen_by_all`, decided as the moves were made): the rest put there were not revealed.
fn move_together_seen(cx: &mut Cx, moves: &[Moving], reason: ZoneReason) -> (Vec<ObjectId>, Vec<ObjectId>) {
    // A simultaneous move, including its replacement bookkeeping, is one rules
    // instruction (CR 614.6, 603.2c), not one instruction per saved permanent.
    let (created, seen, _) = cx.instruction(|cx| replace::event(cx, |cx| move_together_in_event(cx, moves, reason, Alongside::default())), |_| true);
    (created, seen)
}

/// `move_together`, and with the moves, in the same event, `unattached` become unattached (CR 701.3d): what one check of the
/// state-based actions does (CR 704.3). Nothing that leaves is last known without what came off it as it left. What the players
/// `losing` in that check own leaves with them in the event too (CR 800.4a), told of after it (`leave_game`).
pub(crate) fn move_and_unattach(cx: &mut Cx, moves: &[Moving], unattached: Vec<ObjectId>, losing: &[PlayerId], reason: ZoneReason) {
    let with = Alongside { unattached, losing, ..Alongside::default() };
    cx.instruction(|cx| replace::event(cx, |cx| move_together_in_event(cx, moves, reason, with)), |_| true);
}

/// `attachments_ending` for the attachments that come off where they are (`Alongside::unattached`): those `told` doesn't tell of.
/// An Equipment or Aura moved off a permanent that leaves with its owner (`Alongside::losing`) was on it as it left (`equipped_left`,
/// `enchanted_left`).
fn coming_off(cx: &Cx, with: &Alongside, told: &mut Vec<Event>) {
    for event in told.iter_mut() {
        if let Event::Unattached { attachment, from, equipped_left, enchanted_left } = event {
            let losing = with.losing.contains(&cx.s().obj(*from).owner);
            *equipped_left |= losing && cx.chars(*attachment).has_subtype(Subtype::Equipment);
            *enchanted_left |= losing && cx.chars(*attachment).has_subtype(Subtype::Aura);
        }
    }
    for &a in &with.unattached {
        if let Some(host) = Query::attached_to(cx, a)
            && !told.iter().any(|e| matches!(*e, Event::Unattached { attachment, .. } if attachment == a))
        {
            told.push(Event::Unattached { attachment: a, from: host, equipped_left: false, enchanted_left: false });
        }
    }
}

/// The attachments a departure ends (CR 701.3d), read before anything leaves: each permanent of `battlefield` attached to a
/// permanent still there, where it or what it is attached to is `leaving` - an attachment leaving, and every one attached to
/// something leaving. Each pair once, as `battlefield` holds each permanent once. An Equipment or Aura whose host leaves is told to
/// have been on it as it left (`equipped_left`, `enchanted_left`), its characteristics read here, before anything has: `q` is the game as it was then.
fn attachments_ending<'a>(q: &'a impl Query, battlefield: &'a [ObjectId], leaving: impl Fn(ObjectId) -> bool + 'a) -> impl Iterator<Item = Event> + 'a {
    battlefield.iter().filter_map(move |&a| {
        let host = q.obj(a).attached_to?;
        (live(q.state(), host) && q.obj(host).zone.is(ZoneKind::Battlefield) && (leaving(a) || leaving(host))).then(|| {
            let left_with = |kind| leaving(host) && q.chars(a).has_subtype(kind);
            Event::Unattached { attachment: a, from: host, equipped_left: left_with(Subtype::Equipment), enchanted_left: left_with(Subtype::Aura) }
        })
    })
}

/// Construct the unmodified move proposal without applying replacement effects.
fn moving_proposal(cx: &Cx, mut m: Moving, reason: ZoneReason) -> (Moving, ZoneChange) {
    let old = cx.s().obj(m.id).clone();
    let from = old.zone;
    let to = m.to;
    // A spell moved off the stack by any instruction carries its own replacements of that move (`resolve::its_own_exile`):
    // flashback's "instead of putting it anywhere else" (CR 702.34a) and a cast's "exile it instead" (CR 614.1a).
    if from.is(ZoneKind::Stack)
        && let Some(item) = cx.s().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == m.id).copied()
    {
        m = crate::resolve::its_own_exile(cx, &item, m, reason);
    }
    // A card goes to its owner's own hand, library or graveyard, whoever puts it there (CR 400.3).
    let to = match to.kind() {
        ZoneKind::Library | ZoneKind::Hand | ZoneKind::Graveyard | ZoneKind::Exile => Zone::new(to.kind(), old.owner),
        _ => to,
    };
    // Replacement effects of the permanents in play, and of the card itself (CR 614, 616): they change where it goes,
    // how it arrives, or what it arrives with.
    let entry = m.entering.filter(|_| to.is(ZoneKind::Battlefield));
    let proposed = ZoneChange {
        object: m.id,
        from,
        to,
        reason,
        controller: entry.map_or(old.controller, |e| e.controller),
        put_by: to.is(ZoneKind::Battlefield).then(|| m.put_by.player(cx)).flatten(),
        tapped: entry.is_some_and(|e| e.tapped),
        attacking: false,
        counters: [0; CounterKind::COUNT],
        counters_by: entry.map_or(old.controller, |e| e.controller),
        subtypes: SubtypeSet::NONE,
        becomes: AlsoBecomes::NONE,
        reveal: false,
        shuffle: false,
        is_card: !old.token && !old.card_copy,
        madness: None,
        pays_characteristic: m.pays_characteristic,
        cycled: m.cycled,
        exiled_with: None,
        sent_by: ObjectId::NONE,
        flashback: m.flashback,
        exile_instead: m.exile_instead,
        bottom: false,
        countered_to: m.countered_to,
        adventure: m.adventure,
        commander_components: [ObjectId::NONE; 8],
        omen: m.omen,
        rebound: m.rebound,
        on_adventure: false,
        rebounding: false,
        plotted: false,
        destroy: m.destroy || reason == ZoneReason::Destroy,
        regenerated: false,
        regeneration_shield: false,
        shielded: false,
        replaced: false,
    };
    (m, proposed)
}

/// A move of `move_together` whose replacements are worked out already (`Alongside::judged`): the change of zones they left,
/// or None where a static ability keeps it from entering, and what it enters as.
#[derive(Clone, Copy)]
struct Judged {
    id: ObjectId,
    entering: Option<Entering>,
    change: Option<ZoneChange>,
}

/// The replacements of an entry (`entry_replacements`): what it enters as, unless one sent it elsewhere, and the change left.
fn entry_judged(cx: &mut Cx, mut entering: Entering, proposed: ZoneChange) -> (Option<Entering>, ZoneChange) {
    let change = entry_replacements(cx, &mut entering, proposed);
    (Some(entering).filter(|e| change.to.is(ZoneKind::Battlefield) && e.instead.is_none()), change)
}

/// The replacements of a move no entry was prepared for, of `moves`, all made at one time: what it enters as, where one has it enter
/// the battlefield instead of going where it was to (Obstinate Baloth, in place of its discard), and the change left.
fn move_judged(cx: &mut Cx, proposed: ZoneChange, moves: &[Moving]) -> (Option<Entering>, ZoneChange) {
    match replace::zone_change_or_entry(cx, proposed) {
        (change, Some(applied)) => entry_in_place(cx, change, applied, moves),
        (change, None) => (None, change),
    }
}

/// The entry an effect made of a move to elsewhere, `applied` the effects that have had their opportunity (CR 614.5): from then on
/// it is a permanent entering (CR 614.12, 616.1f), so it is prepared as any is - under whose control, as a copy (CR 616.1b-c), its
/// own "as this enters" - and every effect that modifies how it enters applies.
fn entry_in_place(cx: &mut Cx, change: ZoneChange, applied: Vec<replace::Applied>, moves: &[Moving]) -> (Option<Entering>, ZoneChange) {
    let mut entering = Entering { tapped: change.tapped, ..Entering::new(change.object, change.controller) };
    let outer = std::mem::replace(&mut cx.lineage, applied);
    // What modifies how it enters can't choose what moves with it (CR 614.13a).
    let listed = cx.s().moving_together.borrow().len();
    cx.s().moving_together.borrow_mut().extend(moves.iter().map(|m| m.id));
    // A run a question stops is redone with its answer.
    let _ = prepare_entry(cx, &mut entering);
    cx.s().moving_together.borrow_mut().truncate(listed);
    let judged = if entry_forbidden(cx, &entering) {
        cx.record(Event::EntryAttemptFailed { entering: change.object });
        (None, ZoneChange { replaced: true, ..change })
    } else {
        entry_judged(cx, entering, ZoneChange { controller: entering.controller, tapped: entering.tapped, ..change })
    };
    cx.lineage = outer;
    judged
}

/// Begins the working out of permanents that enter at one time: where they are `several`, what each one's devour ability sacrifices
/// waits until all of them have chosen ("all creatures devoured this way are sacrificed at the same time", Mycoloth's ruling,
/// 2008-10-01), on its way meanwhile, so that nothing else can choose it (`moves_already`). What an outer event had waiting is
/// returned, for `devours_end`.
fn devours_begin(cx: &mut Cx, several: bool) -> Option<Vec<ObjectId>> {
    std::mem::replace(&mut cx.g.devouring, several.then(Vec::new))
}

/// All of them have chosen: what they devour is sacrificed together, before any of them enters. Nothing is where the working out
/// stopped on a question (not `done`), to be redone with its answer.
fn devours_end(cx: &mut Cx, outer: Option<Vec<ObjectId>>, done: bool) {
    let devoured = std::mem::replace(&mut cx.g.devouring, outer).unwrap_or_default();
    if devoured.is_empty() {
        return;
    }
    cx.s().moving_together.borrow_mut().retain(|id| !devoured.contains(id));
    if !done {
        return;
    }
    let moves: Vec<Moving> = live_ones(cx, &devoured).into_iter().map(|id| Moving::to(id, Zone::graveyard(cx.s().obj(id).owner))).collect();
    move_together(cx, &moves, ZoneReason::Sacrifice);
}

/// The replacements of `moves`, all one player's, worked out against the game as it is, for the event that will make them.
fn judge_moves(cx: &mut Cx, moves: &[Moving], reason: ZoneReason, judged: &mut Vec<Judged>) {
    for m in moves {
        // A merged permanent's move is judged with its components' as it is made (CR 731.3d-e).
        if !live(cx.s(), m.id) || crate::merge::components(cx, m.id).is_some() {
            continue;
        }
        let (m, proposed) = moving_proposal(cx, *m, m.reason.unwrap_or(reason));
        judged.push(match m.entering {
            Some(e) if entry_forbidden(cx, &e) => Judged { id: m.id, entering: Some(e), change: None },
            Some(e) => {
                let (entering, change) = entry_judged(cx, e, proposed);
                Judged { id: m.id, entering, change: Some(change) }
            }
            None => {
                let (entering, change) = move_judged(cx, proposed, moves);
                Judged { id: m.id, entering, change: Some(change) }
            }
        });
    }
}

/// The moves of `move_together`, as a part of an event its caller carries out (`replace::event`), and with them all that
/// happens with them (`Alongside`, CR 101.4). The new objects, those seen by all as they moved, and the life lost.
fn move_together_in_event(cx: &mut Cx, moves: &[Moving], reason: ZoneReason, with: Alongside) -> (Vec<ObjectId>, Vec<ObjectId>, i32) {
    cx.one_event(|cx| move_together_entering_moves(cx, moves, reason, with))
}

fn move_together_entering_moves(
    cx: &mut Cx,
    moves: &[Moving],
    reason: ZoneReason,
    mut with: Alongside,
) -> (Vec<ObjectId>, Vec<ObjectId>, i32) {
    cx.g.one_event.planning += 1;
    // An object moves once however many times the batch names it: a permanent a spell targets twice ("destroy target
    // artifact and target creature" at an artifact creature, CR 115.3) is destroyed once (CR 400.7). The first move kept.
    // And an object that has changed zones or ceased to exist since it was named is not moved at all: it became a new
    // object with no memory of the old one, and an instruction to move the old one does nothing (CR 400.7) - every verb
    // that moves objects comes here, so none can make a second copy of a card from a stale id. Nor does a token that has
    // left the battlefield: it can't move to another zone or come back onto the battlefield, and stays where it is
    // instead (CR 111.8) - no zone change, so no event, until the state-based actions end it (CR 704.5d).
    let distinct;
    let kept = |i: usize, m: &Moving| live(cx.s(), m.id) && !cx.s().obj(m.id).left_battlefield_token() && !moves[..i].iter().any(|n| n.id == m.id);
    let moves = if moves.iter().enumerate().any(|(i, m)| !kept(i, m)) {
        distinct = moves.iter().enumerate().filter(|&(i, m)| kept(i, m)).map(|(_, m)| *m).collect::<Vec<_>>();
        &distinct[..]
    } else {
        moves
    };
    let before: Vec<ObjectId> = cx.s().battlefield().to_vec();
    // A permanent leaving, phased in or out (CR 702.26d: a phased-out permanent is still on the battlefield, and leaves it when
    // its owner leaves the game, CR 702.26n): what it held "until" it left comes back (`return_until_left`).
    let left_battlefield = moves.iter().any(|m| matches!(cx.s().obj(m.id).zone.kind(), ZoneKind::Battlefield | ZoneKind::PhasedOut));
    // The permanents that could look back, as they are just before the moves (CR 603.10a): only for moves a look-back
    // ability can trigger on - leaving the battlefield or a graveyard, or a public object put into a hand or library (one
    // from a hand or a library, public while a reveal of it is in effect, is known once its move is planned, below) - or where
    // something becomes unattached with them (CR 603.10c).
    let looks_back = !with.unattached.is_empty() || moves.iter().any(|m| {
        let from = cx.s().obj(m.id).zone;
        from.is(ZoneKind::Battlefield)
            || from.is(ZoneKind::Graveyard)
            || ((m.to.is(ZoneKind::Hand) || m.to.is(ZoneKind::Library)) && !from.is(ZoneKind::Hand) && !from.is(ZoneKind::Library))
    });
    let then = if looks_back { crate::settle::Then::now(cx) } else { crate::settle::Then::none() };
    let mut events = Vec::with_capacity(moves.len());
    let mut shuffled = Vec::new();
    let mut created = Vec::with_capacity(moves.len());
    // CR 701.3d: every attachment these moves end, read before any is made.
    events.extend(attachments_ending(cx, &before, |id| moves.iter().any(|m| m.id == id)));
    coming_off(cx, &with, &mut events);
    // CR 614.12, 101.4: what replaces each object's move, and what it arrives with, is worked out against the game as it
    // is before any of them moves - so objects entering together do not see one another on the battlefield (a creature
    // entering with Gev gets none of his counters) and those leaving together still see one another - and only then do
    // they all move. The last-known information of each permanent leaving is taken before any of them leaves (CR 603.10a).
    takeback::settled(cx, Rule::Hands, crate::hand_visibility::sync);
    let hands_before = crate::hand_visibility::mask(cx, cx.cards());
    let cards_before = crate::hand_visibility::cards(cx, cx.cards(), &cx.g.log);
    let mut plans: Vec<Plan> = Vec::with_capacity(moves.len());
    let mut regenerating: Vec<(ObjectId, bool)> = Vec::new();
    let mut shielded: Vec<ObjectId> = Vec::new();
    let mut replaced: Vec<ObjectId> = Vec::new();
    // Also one entering alone: what modifies how it enters can't choose it (CR 614.13a), nor the card melded with it.
    let moving: Vec<ObjectId> = if moves.iter().any(|m| m.entering.is_some()) {
        moves.iter().map(|m| m.id).chain(moves.iter().filter_map(|m| m.entering?.melded)).collect()
    } else {
        Vec::new()
    };
    // Saved and put back as this move is done, so a move made while it is worked out (a replacement's) leaves it as it was.
    let outer_moving = std::mem::replace(&mut *cx.s().moving_together.borrow_mut(), moving);
    // Only life-plus-move instructions need a mixed replacement scheduler; ordinary moves keep their direct path.
    // And where a commander moves under another player's control than its owner's: whether it goes to the command zone instead is
    // its owner's choice (CR 903.9b), in their turn among those of who controls what else moves.
    let another_owns = cx.s().commander && moves.len() > 1 && moves.iter().any(|m| {
        let o = cx.s().obj(m.id);
        o.commander && o.owner != o.controller
    }) && moves.iter().all(|m| m.entering.is_none());
    let mut entries_in_place = Vec::new();
    let mut mixed = if with.changes.is_empty() && !another_owns { None } else {
        let mut proposals: Vec<Proposal> = moves.iter().map(|m| {
            Proposal::ZoneChange(moving_proposal(cx, *m, m.reason.unwrap_or(reason)).1)
        }).collect();
        // A merged token's cards are judged with its move, by the effects for cards alone (CR 731.3d-e), and move only if it does.
        let mut component_indices = vec![None; moves.len()];
        let mut dependencies = Vec::new();
        for (parent, m) in moves.iter().enumerate() {
            if cx.s().obj(m.id).token && crate::merge::components(cx, m.id).is_some_and(|all| all.iter().any(|c| !c.token)) {
                let Proposal::ZoneChange(base) = proposals[parent] else { unreachable!("move proposal") };
                let child = proposals.len();
                proposals.push(Proposal::ZoneChange(ZoneChange { is_card: true, ..base }));
                component_indices[parent] = Some(child);
                dependencies.push((child, parent));
            }
        }
        let mut applied = Vec::new();
        for &LifePart { player, amount, paid, by } in &with.changes {
            let delta = amount as i32;
            if delta != 0 && cx.s().in_game(player) && !blocked(cx, player, delta) && !life_total_cant_change(cx.s(), player) {
                applied.extend(by.map(|by| (proposals.len(), &by.applied[..])));
                proposals.push(Proposal::LifeChange(if paid {
                    LifeChange::paying(player, delta)
                } else {
                    LifeChange { by: by.map(|by| by.controller).or_else(|| cx.effect_controller()), ..LifeChange::of(player, delta) }
                }));
            }
        }
        let replacements_possible = replace::mixed_life_and_zone(cx, &mut proposals, &dependencies, &applied, &mut entries_in_place);
        Some((proposals, component_indices, replacements_possible))
    };
    // A player may have conceded at a question of it, and what is theirs left with them (CR 800.4a). The look-back view of the
    // mixed action is the state after that, immediately before the simultaneous moves (CR 603.10a).
    let recapture = mixed.as_ref().is_some_and(|(_, _, possible)| *possible);
    let before = if recapture { cx.s().battlefield().to_vec() } else { before };
    let then = if recapture && looks_back { crate::settle::Then::now(cx) } else { then };
    if recapture {
        events.clear();
        events.extend(attachments_ending(cx, &before, |id| moves.iter().any(|m| m.id == id && live(cx.s(), id))));
        coming_off(cx, &with, &mut events);
    }
    if let Some((proposals, _, _)) = &mixed {
        with.life.extend(proposals.iter().filter_map(|p| match *p {
            Proposal::LifeChange(l) if l.amount != 0 => Some((l.player, l.amount, l.paid)),
            _ => None,
        }));
    }
    // Each is asked about in its controller's turn (CR 101.4, 616.1): whose it is, or whom it enters under.
    let mover = |cx: &Cx, m: &Moving| m.entering.map_or_else(|| cx.s().obj(m.id).controller, |e| e.controller);
    let order = if mixed.is_some() { None } else { replace::in_turn_order(cx, moves.iter().map(|m| mover(cx, m))) };
    let outer_devouring = devours_begin(cx, moves.len() > 1);
    for n in 0..moves.len() {
        let move_index = order.as_ref().map_or(n, |order| order[n]);
        let selected = moves[move_index];
        if mixed.is_some() && !live(cx.s(), selected.id) { continue; }
        let m = &selected;
        let reason = m.reason.unwrap_or(reason);
        let old = cx.s().obj(m.id).clone();
        let from = old.zone;
        let (mut m, proposed) = moving_proposal(cx, *m, reason);
        let entry = m.entering.filter(|_| proposed.to.is(ZoneKind::Battlefield));
        // One a static ability keeps from entering, as it would exist with what its own replacements made of it (CR 614.17d),
        // can't: no other replacement effect modifies or replaces the event (CR 614.17c), and it stays where it is - closed
        // in the history as an entry stopped without a move.
        let judged = with.judged.iter().find(|judged| judged.id == m.id);
        if judged.map_or_else(|| entry.is_some_and(|e| entry_forbidden(cx, &e)), |judged| judged.change.is_none()) {
            cx.record(Event::EntryAttemptFailed { entering: m.id });
            replaced.push(m.id);
            continue;
        }
        let requested_to = proposed.to;
        // A permanent entering is judged as it would exist on the battlefield (CR 614.12), and its own replacements are
        // ordered with the others (CR 616.1). One its own replacement sent elsewhere instead does not enter at all.
        // A merged permanent that is a token, cards among its components, leaving the battlefield: its move and its card
        // components' are judged together (CR 731.3d-e, `replace::mixed_life_and_zone`).
        let mut cards_judged = None;
        let change = if let Some((proposals, _, _)) = mixed.as_mut() {
            let Proposal::ZoneChange(z) = proposals[move_index] else { unreachable!("mixed move proposal remains a zone change") };
            match entries_in_place.iter().position(|&(at, _)| at == move_index) {
                Some(at) => {
                    let (_, applied) = entries_in_place.swap_remove(at);
                    let (entering, change) = entry_in_place(cx, z, applied, moves);
                    m.entering = entering;
                    change
                }
                None => z,
            }
        } else if let Some(&Judged { entering, change: Some(change), .. }) = judged {
            m.entering = entering;
            change
        } else {
            match entry {
                Some(e) => {
                    let (entering, change) = entry_judged(cx, e, proposed);
                    m.entering = entering;
                    change
                }
                None if (from.is(ZoneKind::Battlefield) || from.is(ZoneKind::PhasedOut))
                    && old.token
                    && crate::merge::components(cx, m.id).is_some_and(|all| all.iter().any(|c| !c.token)) =>
                {
                    let mut pair = [Proposal::ZoneChange(proposed), Proposal::ZoneChange(ZoneChange { is_card: true, ..proposed })];
                    replace::mixed_life_and_zone(cx, &mut pair, &[(1, 0)], &[], &mut Vec::new());
                    let [Proposal::ZoneChange(change), Proposal::ZoneChange(cards)] = pair else { unreachable!("move proposals") };
                    cards_judged = Some(cards);
                    change
                }
                None => {
                    let (entering, change) = move_judged(cx, proposed, moves);
                    m.entering = entering;
                    change
                }
            }
        };
        // If an entry attempt is stopped without a move, close that attempt in the history. The same old object can
        // later try to enter again, and its later entry must not inherit sacrifices made during this attempt (CR 400.7).
        if entry.is_some() && (change.regenerated || change.shielded || change.replaced) {
            cx.record(Event::EntryAttemptFailed { entering: m.id });
        }
        // Destroyed in another way by the same event, it is still saved.
        if proposed.destruction() && (change.regenerated || change.shielded || change.replaced) {
            replace::spared(cx, m.id);
        }
        // A regeneration shield replaced the destruction (CR 701.19a, 614.8): it never happens (CR 614.6), and the permanent
        // is regenerated instead, once every move is worked out.
        if change.regenerated {
            regenerating.push((m.id, change.regeneration_shield));
            continue;
        }
        // A shield counter replaced the destruction (CR 122.1c, 614.6): it never happens, and a shield counter is removed from the
        // permanent instead, once every move is worked out.
        if change.shielded {
            shielded.push(m.id);
            continue;
        }
        if change.replaced {
            replaced.push(m.id);
            continue;
        }
        let m = &m;
        let to = change.to;
        // Madness (CR 702.35a) exiled a discarded card in place of its graveyard, one of the replacements above: it was
        // still discarded, and the linked ability is queued below, once the exiled card exists - if no later effect sent
        // it on elsewhere, so that it was "exiled this way".
        let madness = change.madness.filter(|_| to.is(ZoneKind::Exile));
        // A merged permanent leaving the battlefield (CR 731.3): one permanent leaves, and each of its components goes to the
        // zone it goes to (CR 731.3d) - but a token one, whose components that are cards a replacement effect for cards alone
        // moves instead (CR 731.3e), judged as the move would be of a card. Where none does, they go as the permanent does.
        let components = if from.is(ZoneKind::Battlefield) || from.is(ZoneKind::PhasedOut) { crate::merge::components(cx, m.id) } else { None };
        let components = components.map(|all| {
            // Judged with the permanent's move, they go as it does until an effect for cards alone moves them.
            let card_move = (old.token && all.iter().any(|c| !c.token)).then(|| {
                mixed.as_ref().and_then(|(proposals, indices, _)| {
                    indices[move_index].and_then(|at| match proposals[at] { Proposal::ZoneChange(z) => Some(z), _ => None })
                }).or(cards_judged).unwrap_or(ZoneChange { is_card: true, ..change })
            });
            (all, card_move.filter(|z| !(z.regenerated || z.shielded || z.replaced)))
        });
        // Whatever it leaves, it is as it last existed there (CR 400.7, 608.2h, 113.7a): what an ability of it, or one it
        // created, reads once it is gone.
        let last_known = if from.is(ZoneKind::Battlefield) { departure_known_of(cx, m.id) } else { last_known_of(cx, m.id) };
        let turn = cx.s().turn.number;
        // A permanent is what its entry makes it (`arrive`).
        let entry = to.is(ZoneKind::Battlefield).then(|| {
            let entry = m.entering.unwrap_or_else(|| Entering::new(m.id, change.controller));
            as_replaced(cx, entry, &change)
        });
        let mut new = Obj::new(old.card, old.owner, to);
        // An Adventure its controller exiled as it resolved (CR 716.3d), if no later effect sent it elsewhere: that player may
        // play the card for as long as it stays exiled.
        if change.on_adventure && to.is(ZoneKind::Exile) {
            new.on_adventure = Some(old.controller);
        }
        new.controller = if to.is(ZoneKind::Stack) { old.controller } else { old.owner };
        new.token = old.token;
        new.commander = old.commander;
        new.commander_id = old.commander_id;
        new.commander_return_pending = old.commander && (to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile));
        new.controlled_since = turn;
        new.card_copy = old.card_copy;
        // A card a replacement effect exiled is exiled with that effect's source as it arrives, where the effect's object has
        // an ability that refers to the cards exiled with it (CR 607.2b, 406.6): never "until" anything.
        if to.is(ZoneKind::Exile)
            && let Some(by) = change.exiled_with
        {
            crate::given::linked(cx, by);
            new.exiled = Some(ExileLink::new(by, from, false));
        }
        // CR 708.4: a card turned face down before it is put on the stack, cast by morph or disguise (CR 702.37c, 702.168b), is a
        // face-down spell, with the face-down values in layer 1b (CR 613.2b) over no copy effect. One that goes anywhere else
        // but the battlefield arrives face up (CR 708.9), a new object (CR 400.7).
        if to.is(ZoneKind::Stack) && let Some(values) = turned_face_down(cx, &old) {
            new.face_down = true;
            new.marks.face_down_as = Some(values.into());
        }
        // Whether all players can see it as it moves (CR 603.10a), decided now, before anything moves.
        let seen_by_all = (to.is(ZoneKind::Hand) || to.is(ZoneKind::Library)) && seen_by_all(cx, m.id, change.reveal || m.revealed);
        if layers::verifying()
            && (to.is(ZoneKind::Hand) || to.is(ZoneKind::Library))
            && matches!(from.kind(), ZoneKind::Hand | ZoneKind::Library | ZoneKind::Sideboard)
            && !m.revealed
            && !change.reveal
            && reason != ZoneReason::Draw
        {
            verify_reveal_carried(cx, m.id);
        }
        // The permanent's move is its topmost component's (CR 731.2a, 731.3): the card or token it has been.
        if let Some(top) = components.as_ref().and_then(|(all, _)| all.iter().find(|c| c.top)) {
            new.card = top.card;
            new.token = top.token;
            new.commander_id = top.commander_id;
            new.commander = top.commander_id.is_some();
            new.commander_return_pending = new.commander && (to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile));
        }
        let counters_remain = counters::remain(cx, m.id);
        plans.push(Plan { m: Moving { entering: entry, ..*m }, reason, old, from, to, requested_to, change, madness, new, last_known, seen_by_all, components, counters_remain, rank: plans.len() });
    }
    *cx.s().moving_together.borrow_mut() = outer_moving;
    devours_end(cx, outer_devouring, true);
    // They move in the order listed, whoever chose first.
    if order.is_some() {
        let place = |id: ObjectId| moves.iter().position(|m| m.id == id);
        plans.sort_by_key(|p| place(p.m.id));
        for (rank, plan) in plans.iter_mut().enumerate() {
            plan.rank = rank;
        }
        regenerating.sort_by_key(|r| place(r.0));
        shielded.sort_by_key(|&id| place(id));
        replaced.sort_by_key(|&id| place(id));
    }
    // They receive their timestamps at once, in an order that is the rules' and their players' (CR 613.7m), asked once what each
    // enters as is known. Unanswered yet, the run goes on with the order listed and is replayed with the answer.
    if plans.len() > 1 {
        let receiving: Vec<Receiving> = plans.iter().map(|p| match &p.m.entering {
            Some(entering) => Receiving::entering(cx, entering),
            None => Receiving::put(cx, p.m.id, p.to.kind()),
        }).collect();
        if let Ok(order) = timestamp_order::chosen(cx, &receiving) {
            for (rank, place) in order.into_iter().enumerate() {
                plans[place].rank = rank;
            }
        }
    }
    // Every question of it is answered (CR 616.1, 614.12), and it happens now.
    cx.g.one_event.planning -= 1;
    cx.event_happens();
    // Nothing enters under the control of a player who has left the game (CR 800.4b).
    let planned = plans.len();
    plans.retain(|p| live(cx.s(), p.m.id) && p.m.entering.is_none_or(|e| cx.s().in_game(e.controller)));
    // The changes of life of the same action are replaced, and judged allowed, against the same game the moves were, before
    // any of them is made (CR 101.4, 616.1): a permanent leaving in this action still stops or replaces them.
    with.retain(cx);
    // The permanents regenerated, shielded or otherwise replaced instead of moving stay (CR 701.19a, 614.6): no attachment
    // of theirs ends for their sake, but for one that comes off with the moves.
    if !regenerating.is_empty() || !shielded.is_empty() || !replaced.is_empty() || plans.len() < planned {
        let moving = |id: &ObjectId| plans.iter().any(|p| p.m.id == *id);
        events.retain(|e| !matches!(e, Event::Unattached { attachment, from, .. } if !moving(attachment) && !moving(from) && !with.unattached.contains(attachment)));
        for event in &mut events {
            if let Event::Unattached { from, equipped_left, enchanted_left, .. } = event {
                let left = moving(from) || with.losing.contains(&cx.s().obj(*from).owner);
                *equipped_left &= left;
                *enchanted_left &= left;
            }
        }
    }
    let mut rebounds: Vec<(ObjectId, PlayerId, CardId)> = Vec::new();
    let mut plots: Vec<ObjectId> = Vec::new();
    // A card from a hand, a library or outside the game that all players can see as it is put into a hand or a library is
    // looked back on too (CR 603.10a), which the moves' planned destinations and reveals say.
    let then = if !then.taken() && plans.iter().any(|p| p.seen_by_all) {
        crate::settle::Then::now(cx)
    } else {
        then
    };
    let seen: Vec<ObjectId> = plans.iter().filter(|p| p.seen_by_all).map(|p| p.m.id).collect();
    // The cards put into a graveyard, by that graveyard's player, as they arrive: their owner may arrange them (CR 404.3).
    // A token or a copy of a card ceases to exist there (CR 111.7, 704.5d-e), so it is in no order anyone can ask.
    let mut binned: Vec<(PlayerId, ObjectId)> = Vec::new();
    let mut entered: Vec<ObjectId> = Vec::new();
    // The permanents that arrive attacking (CR 508.4), put into the combat once they all are there: what the instruction says
    // each attacks, or nothing where only a replacement says it does (CR 614.1c).
    let mut attacking_arrivals: Vec<(ObjectId, Option<Target>)> = Vec::new();
    // The new objects of a merged permanent's components other than its topmost (CR 731.3): after every other, so the objects
    // returned line up with the moves asked for, and an effect that finds what the permanent became finds them too (CR
    // 731.3c, `merge::became_all`).
    let mut separated: Vec<ObjectId> = Vec::new();
    // The components put into one library together, the owner's to order (CR 731.3a).
    let mut into_library: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
    // The cards replacement effects put into a library in place of another zone: (library, bottom, card, effect's source).
    let mut redirected: Vec<(PlayerId, bool, ObjectId, ObjectId)> = Vec::new();
    // Every card this move puts on an end of a library rather than shuffling it in, with whether it is the bottom.
    let mut placed: Vec<(ObjectId, bool)> = Vec::new();
    // CR 400.7f follows only Auras that actually reach their owner's graveyard, and only a host that actually leaves
    // in this simultaneous batch (not one whose destruction was regenerated/replaced). Preserve that relation in the
    // history: adjacent same-cause records alone cannot distinguish separate instructions from simultaneous moves.
    let aura_hosts: Vec<(ObjectId, ObjectId)> = plans.iter().filter_map(|p| {
        if !p.from.is(ZoneKind::Battlefield) || p.to != Zone::graveyard(p.old.owner)
            || !p.last_known.subtypes.has(Subtype::Aura) { return None; }
        let host = p.old.attached_to?;
        let together = plans.iter().any(|h| h.m.id == host && h.from.is(ZoneKind::Battlefield) && !h.to.is(ZoneKind::Battlefield));
        (together || p.m.aura_host_left == Some(host)).then_some((p.m.id, host))
    }).collect();
    let turn = cx.s().turn.number;
    let retained_statics = if layers::has_lingering_statics(cx.cards(), cx.s()) {
        let departing: Vec<ObjectId> = plans.iter()
            .filter(|p| p.from.is(ZoneKind::Battlefield) && !p.to.is(ZoneKind::Battlefield))
            .map(|p| p.m.id).collect();
        layers::departing_statics(cx.cards(), cx.s(), &cx.g.log, &departing)
    } else { Vec::new() };
    // What is told of each after its move.
    let mut told = Vec::new();
    // Each one's timestamp, and after it those of a merged permanent's other components, its owner's as it is (CR 731.3).
    let parts = |p: &Plan| p.components.as_ref().map_or(0, |(all, _)| all.iter().filter(|c| !c.top).count());
    let stamps = timestamps(cx, &plans.iter().map(|p| (p.rank, 1 + parts(p))).collect::<Vec<_>>());
    for (Plan { m, reason, old, from, to, requested_to, change, madness, mut new, last_known, components, counters_remain, .. }, stamp) in plans.into_iter().zip(stamps) {
        let m = &m;
        let entering = m.entering.is_some();
        let row = cx.st().last_known_push(last_known);
        cx.st().zone_remove(from, m.id);
        // A basic land of a Limited event's supply (`GameState::outside_supply`) that leaves the sideboard, however it is
        // brought into the game (CR 400.11b), is replaced there by another, since a Limited sideboard holds any number of them.
        if from.is(ZoneKind::Sideboard) && cx.s().outside_supply.contains(&cx.s().obj(m.id).card) {
            let supplied = cx.s().obj(m.id).clone();
            let fresh = cx.st().push_obj(supplied);
            cx.st().zone_push(from, fresh);
        }
        // A spell that leaves the stack by any move other than resolving or being countered (exiled, bounced) does not
        // resolve: it is gone from the stack.
        if from.is(ZoneKind::Stack)
            && let Some(at) = cx.s().stack.iter().position(|i| i.kind == StackKind::Spell && i.object == m.id)
        {
            cx.st().stack_remove(at);
        }
        let new_token = new.token;
        let new_id = if let Some(e) = &m.entering {
            arrive(cx, e, Arrival::Moved, stamp, &mut told)
        } else {
            new.timestamp = stamp;
            let new_id = cx.st().push_obj(new);
            if counters_remain && counters::remain_in(to.kind()) {
                counters::keep(cx, &old, m.id, new_id, &change.counters);
            }
            // The counters it arrives with are on it as it arrives (CR 614.1c), announced after its move.
            counters::place_arrived(cx, new_id, change.counters, change.counters_by, &mut told);
            note_statics(cx, new_id);
            // A library is entered at its top (CR 401.4), unless the replacement that put it there says its bottom.
            if to.is(ZoneKind::Library) && !change.bottom {
                cx.st().zone_insert(to, 0, new_id);
            } else {
                cx.st().zone_push(to, new_id);
            }
            new_id
        };
        // Put into a library by a replacement effect in place of another zone (Library of Leng's discard): with the others
        // put on the same end of it in this move, in the order its owner arranges (CR 401.4). A move asked for into a library
        // is arranged by the instruction making it (`put_into_library`), a merged permanent's cards by CR 731.3a below.
        if to.is(ZoneKind::Library) && !change.shuffle && !requested_to.is(ZoneKind::Library) && components.is_none() {
            redirected.push((to.player, change.bottom, new_id, change.sent_by));
        }
        // Put on an end of a library, not shuffled in: a library this move shuffles keeps it there (CR 701.24g).
        if to.is(ZoneKind::Library) && !change.shuffle {
            placed.push((new_id, change.bottom));
        }
        if to.is(ZoneKind::Graveyard) && !new_token && !old.card_copy {
            binned.push((to.player, new_id));
        }
        // Each other component of a merged permanent goes there too, a new object of its own (CR 731.3), arriving from no zone
        // as a component, not as a permanent that left: what triggers on a card put into a zone sees it, and what triggers on
        // a permanent leaving sees the one permanent (CR 731.3, the release notes' "one creature died, three cards were put
        // into the graveyard"). Face down, it is revealed as it moves (CR 708.9).
        let mut part_events: Vec<Event> = Vec::new();
        if let Some((all, card_move)) = &components {
            let mut group = vec![new_id];
            for (nth, c) in all.iter().filter(|c| !c.top).enumerate() {
                // What the effects made of the permanent's move, or of its card components', they made of this one's (CR 731.3d-e):
                // where it goes, what it is exiled with and the counters it arrives with.
                let its = card_move.as_ref().filter(|_| !c.token).unwrap_or(&change);
                // One that went to the command zone, as a commander (CR 903.9b) or for its Astrotorium card back (CR 718.6), went
                // there alone.
                let (mut to_c, sent_by) = if its.to.is(ZoneKind::Command) && matches!(requested_to.kind(), ZoneKind::Hand | ZoneKind::Library | ZoneKind::Graveyard) {
                    (requested_to, ObjectId::NONE)
                } else {
                    (its.to, its.sent_by)
                };
                // A component with an Astrotorium card back goes to the junkyard whatever the topmost is (CR 718.6, 731.3).
                if !c.token && cx.card(c.card).attraction_lights != 0 && matches!(to_c.kind(), ZoneKind::Hand | ZoneKind::Library | ZoneKind::Graveyard) {
                    to_c = Zone::COMMAND;
                }
                if c.commander_id.is_some_and(|identity| change.commander_components.contains(&identity)) {
                    to_c = Zone::COMMAND;
                }
                let mut part = Obj::new(c.card, old.owner, to_c);
                // Exiled with the effect's source as the permanent is (CR 607.2b, 731.3d).
                if to_c.is(ZoneKind::Exile)
                    && let Some(by) = its.exiled_with
                {
                    crate::given::linked(cx, by);
                    part.exiled = Some(ExileLink::new(by, from, false));
                }
                part.token = c.token;
                part.commander_id = c.commander_id;
                part.commander = c.commander_id.is_some();
                part.commander_return_pending = part.commander && (to_c.is(ZoneKind::Graveyard) || to_c.is(ZoneKind::Exile));
                part.controlled_since = turn;
                part.timestamp = stamp + 1 + nth as u32;
                let part_id = cx.st().push_obj(part);
                if to_c.is(ZoneKind::Library) {
                    cx.st().zone_insert(to_c, 0, part_id);
                    // On top with the permanent's own card, unless the move shuffles them in (CR 731.3a, 701.24g).
                    if !change.shuffle {
                        placed.push((part_id, false));
                    }
                } else {
                    cx.st().zone_push(to_c, part_id);
                }
                if to_c.is(ZoneKind::Graveyard) && !c.token {
                    binned.push((to_c.player, part_id));
                }
                part_events.push(Event::ZoneChange { old: m.id, new: part_id, from: Zone::GONE, to: to_c, reason, part: true, put_by: None, enchanted_left: None, from_revealed_hand: false, to_revealed_hand: false, shuffled_in: change.shuffle && to_c.is(ZoneKind::Library), arranged: false, arranged_first: false, sent_by });
                // The counters it arrives with are those of the zone the effects sent it to.
                let arriving = if to_c == its.to { its.counters } else { [0; CounterKind::COUNT] };
                if counters_remain && counters::remain_in(to_c.kind()) {
                    counters::keep(cx, &old, m.id, part_id, &arriving);
                }
                counters::place_arrived(cx, part_id, arriving, its.counters_by, &mut part_events);
                if c.face_down {
                    part_events.push(Event::Revealed { player: old.owner, card: part_id });
                }
                if to_c == to {
                    group.push(part_id);
                }
                separated.push(part_id);
            }
            if to.is(ZoneKind::Library) && !change.shuffle && group.len() > 1 {
                into_library.push((to.player, group));
            }
        }
        // A copy effect that didn't copy color left it the colors of the values beneath (CR 707.9c), which its other effects
        // ending once it is gone no longer change: it keeps the copiable values it last had (CR 400.7), what a copy of it as it
        // last existed copies.
        let kept = cx.s().obj(m.id).copy.filter(Copiable::color_uncopied).map(|c| c.colored(layers::copiable_colors(cx.cards(), cx.s(), m.id)));
        cx.st().update_obj(m.id, |o| {
            o.became = Some(new_id);
            o.last_known = Some(row);
            if kept.is_some() {
                o.copy = kept;
            }
        });
        // "Reveal it and shuffle it into its owner's library instead" (CR 701.20a, 701.24a).
        if change.reveal {
            cx.emit(Event::Revealed { player: old.owner, card: new_id });
        }
        // Shuffled once every card of the move has arrived (below), announced after the move that put it there is: one
        // shuffle of that library for each effect that shuffles it (CR 701.24f).
        if change.shuffle && to.is(ZoneKind::Library) {
            shuffled.push(to.player);
        }
        // Rebound exiled it as it resolved (CR 702.88a), if no later effect sent it elsewhere: its delayed triggered ability is
        // created once the move is recorded.
        if change.rebounding && to.is(ZoneKind::Exile) {
            rebounds.push((new_id, old.controller, old.card));
        }
        // Lilah's exile put it there (CR 702.170a), if no later effect sent it elsewhere: it becomes plotted, for its owner.
        if change.plotted && to.is(ZoneKind::Exile) {
            plots.push(new_id);
        }
        if let Some(madness) = madness {
            // "When you do" (CR 702.35a, 603.12): a reflexive trigger of the exiled card, its owner's.
            cx.st().trigger_push(PendingTrigger { chosen: None, cause: None, serial: 0, event_amount: None,
                source: new_id,
                ability: AbilityRef::madness(old.card),
                controller: old.owner,
                subject: Target::None,
                data: madness.data(),
                members: cantrip_state::Span::default(),
                count: None,
                since: None,
                acquired: Acquired::OWN,
                instance: Acquired::OWN,
                words: None,
            });
        }

        // A permanent that leaves the battlefield leaves combat (CR 506.4).
        if from.is(ZoneKind::Battlefield) {
            remove_from_combat(cx, &[m.id]);
        }
        events.push(Event::ZoneChange { old: m.id, new: new_id, from, to, reason, part: false, put_by: change.put_by.filter(|_| to.is(ZoneKind::Battlefield)), enchanted_left: aura_hosts.iter().find_map(|&(a, h)| (a == m.id).then_some(h)), from_revealed_hand: from.is(ZoneKind::Hand) && (hands_before & (1 << from.player.0) != 0 || cards_before.contains(&m.id)), to_revealed_hand: false, shuffled_in: change.shuffle && to.is(ZoneKind::Library), arranged: false, arranged_first: false, sent_by: change.sent_by });
        events.append(&mut part_events);
        // CR 708.9: a face-down permanent or spell that moves to any other zone is revealed to all players by its owner as
        // it moves - where it arrives face up, as a card going anywhere but exile face down does.
        if old.face_down
            && matches!(from.kind(), ZoneKind::Battlefield | ZoneKind::PhasedOut | ZoneKind::Stack)
            && !entering
            && !cx.s().obj(new_id).face_down
        {
            events.push(Event::Revealed { player: old.owner, card: new_id });
        }
        events.append(&mut told);
        created.push(new_id);
        if entering {
            entered.push(new_id);
        }
        if entering && (m.attacking.is_some() || change.attacking) {
            attacking_arrivals.push((new_id, m.attacking));
        }
    }
    // In the combat as it arrives, before anything of its entry is announced: attacking what the instruction names, or else what
    // its controller chooses (CR 508.4, 508.4e).
    for (id, named) in attacking_arrivals {
        match named {
            Some(defender) => enter_attacking(cx, &[id], defender),
            None => enter_attacking_by_choice(cx, &[id]),
        }
    }
    // What entered attached to a permanent became attached to it (CR 301.5e, 303.4f).
    as_attached_together(cx, entered.iter().copied());
    if binned.len() > 1 {
        arrange_graveyards(cx, &binned);
    }
    // The moves are one simultaneous event: every card of it is in place first, and then each library a replacement of it
    // shuffles is randomized except the cards the same move put in a specific position in it, which keep their end (CR
    // 701.24g: Darksteel Colossus shuffled in while Gravebane Zombie goes on top) - whatever order the move listed its
    // cards in. Shuffled physically once however many effects shuffle it (each is still its own shuffle, CR 701.24f, as
    // recorded below), in seat order, so the game's generator is drawn in an order the move's own order does not change.
    // The cards on an end are ordered by their owner afterwards as in any library (CR 401.4, 731.3a), the question naming
    // only them.
    shuffled.sort_by_key(|p| p.0);
    let mut libraries = shuffled.clone();
    libraries.dedup();
    for player in libraries {
        shuffle_except_placed(cx, player, &placed);
    }
    // Two or more cards put on the same end of a library together are in the order their owner arranges, which they don't
    // reveal (CR 401.4, 731.3a), as the moves record (`arranged`): whoever orders them - a merged permanent's and the cards
    // replacements sent there, below; the instruction that asked for the move, after it (`put_into_library`).
    let mut arranged: Vec<ObjectId> = Vec::new();
    if placed.len() > 1 {
        for &(id, bottom) in &placed {
            let library = cx.s().obj(id).zone;
            if placed.iter().any(|&(other, b)| other != id && b == bottom && cx.s().obj(other).zone == library) {
                arranged.push(id);
            }
        }
    }
    for (owner, group) in into_library {
        crate::merge::arrange_in_library(cx, owner, &group);
    }
    if redirected.len() > 1 {
        arrange_redirected_into_libraries(cx, &redirected);
    }
    created.extend(separated);
    for effect in retained_statics {
        cx.st().effect_push(effect);
    }
    // What each permanent was as it entered (CR 603.6a, 614.12): judged once they are all there, as each one's continuous effects
    // reach the ones entering with it, and recorded with the moves so the history can say it however they change after.
    for permanent in entered {
        events.push(entered_event(cx, permanent));
    }
    note_exiled(cx, moves, &events);
    // What happens with the moves (`Alongside`, CR 101.4), announced with them in one batch.
    let dealt = with.dealt;
    let lost = with.happen(cx, &mut events);
    if !dealt.is_empty() {
        events.splice(0..0, dealt.iter().copied());
    }
    let hands_after = crate::hand_visibility::mask(cx, cx.cards());
    // A card a rule keeps public alone is judged by the rule as it now stands. One the rule finds through this very move's
    // record (Firestorm Phoenix's "that card", the object the Phoenix became) is not yet in the history here: its arrival is
    // public by where it came from, and `hand_visibility::sync` shows it to each seat once the batch is recorded.
    let cards_after = crate::hand_visibility::cards(cx, cx.cards(), &cx.g.log);
    // The first arranged record begins this move's (`arranged_first`), so a reader can tell them from the next move's.
    let mut first = true;
    for event in &mut events {
        if let Event::ZoneChange { new, to, to_revealed_hand, arranged: in_order, arranged_first, .. } = event {
            *to_revealed_hand = to.is(ZoneKind::Hand) && (hands_after & (1 << to.player.0) != 0 || cards_after.contains(new));
            *in_order = !arranged.is_empty() && arranged.contains(new);
            *arranged_first = *in_order && std::mem::take(&mut first);
        }
    }
    let start = cx.emit_batch_at(&events, Some(crate::settle::Before { battlefield: &before, then: &then, seen_by_all: &seen }));
    // Each shuffle names the move it happened with, whose cards on the library's ends kept their place (CR 701.24g): by how
    // many records before it the move's begin, never by a place in the history, so the event says the same wherever the two
    // come to stand (what a mana ability did, carried over a take-back, `takeback::placed_event`).
    for player in shuffled {
        let back = (cx.g.log.len() - start) as u32;
        let at = cx.g.log.len();
        let event = Event::Shuffled { player, with_move: Some(back) };
        cx.record(event);
        settle::collect_triggers(cx, &event, None, at);
    }
    // What happens instead of the destructions regeneration shields and shield counters replaced (CR 701.19a, 122.1c): with
    // the moves, so nothing that left in them sees a permanent become tapped or a counter removed (CR 603.10), and what entered
    // in them does (CR 603.6a).
    regenerate_instead(cx, &regenerating);
    for &id in &shielded {
        counters::remove(cx, id, CounterKind::Shield, 1);
    }
    // "At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost" (CR 702.88a).
    for (card, controller, printed) in rebounds {
        let since = cx.g.log.len() as u32;
        cx.st().delayed_push(cantrip_state::Delayed { chosen: None,
            when: DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(controller) },
            source: card,
            controller,
            ability: AbilityRef::rebound(printed),
            subject: Target::None,
            members: cantrip_state::Span::default(),
            since,
            acquired: Acquired::OWN,
            words: None,
            unless: None,
        });
    }
    // "It becomes plotted" (CR 702.170a, 702.170d): its owner may cast it without paying its mana cost, as a sorcery, on a later
    // turn. It is plotted the one way every card is (`Game::become_plotted`), so it is a plotted event too.
    for card in plots {
        cantrip_api::Game::become_plotted(cx, card);
    }
    // What was exiled or phased out until it left comes back once all of the event has happened (CR 610.3, 610.4).
    if left_battlefield {
        replace::left_battlefield(cx);
    }
    (created, seen, lost)
}

/// "Note the mana value of each card as it's put into exile" (`CardDef::notes_exiled_mana_values`), for the cards `moved` put
/// there, as `events` say: each permanent that has it, and did not enter with those moves, notes the greatest of the turn. A
/// card exiled face down has no characteristics, so its mana value is 0 (CR 406.3, 202.3a), which raises none. No event and
/// nothing that uses the stack.
fn note_exiled(cx: &mut Cx, moved: &[Moving], events: &[Event]) {
    let face_down = |id| moved.iter().any(|m| m.id == id && m.face_down);
    let exiled = events.iter().filter_map(|event| match *event {
        Event::ZoneChange { old, new, to, .. } if to.is(ZoneKind::Exile) && !face_down(old) => Some(new),
        _ => None,
    });
    let cards = exiled.filter(|&id| !cx.s().obj(id).token && !cx.s().obj(id).card_copy);
    let Some(greatest) = cards.map(|id| Query::mana_value(&*cx, id)).max() else { return };
    let arrived = |id| events.iter().any(|event| matches!(*event, Event::ZoneChange { new, .. } if new == id));
    let noting: Vec<ObjectId> = (cx.s().battlefield().iter().copied())
        .filter(|&id| cx.cards().texts(cx.s(), cx.s().obj(id)).any(|card| cx.cards().get(card).notes_exiled_mana_values))
        .filter(|&id| !arrived(id) && !cx.lost_all_abilities(id))
        .collect();
    for id in noting {
        cx.st().note_mana_value(id, greatest);
    }
}

/// CR 701.24g: "If an effect would cause a player to shuffle a library at the same time that an object would be put into a
/// certain position in that library, the result is a shuffled library that's randomized except that the object is in the
/// specified position." `player`'s library is shuffled with the cards `placed` there by the same move taken out of it - those
/// on top and those on the bottom each keep their order and their end - and put back on their ends after.
fn shuffle_except_placed(cx: &mut Cx, player: PlayerId, placed: &[(ObjectId, bool)]) {
    let library = Zone::library(player);
    let end = |bottom: bool| -> Vec<ObjectId> {
        cx.s().zone(library).iter().copied().filter(|id| placed.iter().any(|&(p, b)| p == *id && b == bottom)).collect()
    };
    let (top, bottom) = (end(false), end(true));
    for &card in top.iter().chain(&bottom) {
        cx.st().zone_remove(library, card);
    }
    crate::turn::shuffle_in(cx, library);
    for (at, &card) in top.iter().enumerate() {
        cx.st().zone_insert(library, at, card);
    }
    for &card in &bottom {
        cx.st().zone_push(library, card);
    }
}

/// CR 401.4: "If an effect puts two or more cards in a specific position in a library at the same time, the owner of those
/// cards may arrange them in any order", and doesn't reveal it - the cards replacement effects put on one end of a library
/// together in place of another zone (Library of Leng's "you get to decide the order the cards are placed on the library",
/// the rulings; Pulmonic Sliver's slivers dying together; Wheel of Sun and Moon's bottom). Each owner, in APNAP order (CR
/// 101.4), is asked for the order of those on each end, top first, the question theirs alone; the cards take the places
/// they arrived at in that order.
fn arrange_redirected_into_libraries(cx: &mut Cx, redirected: &[(PlayerId, bool, ObjectId, ObjectId)]) {
    let players: Vec<PlayerId> = cx.s().apnap().collect();
    for owner in players {
        for bottom in [false, true] {
            let mine: Vec<(ObjectId, ObjectId)> =
                redirected.iter().filter(|&&(p, b, _, _)| p == owner && b == bottom).map(|&(_, _, card, by)| (card, by)).collect();
            if mine.len() < 2 {
                continue;
            }
            let library = Zone::library(owner);
            // Top first, as they lie, and the places they hold.
            let (places, listed): (Vec<usize>, Vec<ObjectId>) = cx
                .s()
                .zone(library)
                .iter()
                .enumerate()
                .filter(|(_, id)| mine.iter().any(|&(card, _)| card == **id))
                .map(|(at, &id)| (at, id))
                .unzip();
            if listed.len() < 2 {
                continue;
            }
            let source = match mine[0].1 {
                by if by != ObjectId::NONE => by,
                _ => listed[0],
            };
            let kind = if bottom { DestinationKind::LibraryBottom } else { DestinationKind::LibraryTop };
            let ask = RequestKind::DistributeCards {
                source,
                cards: listed.clone(),
                destinations: vec![Destination { kind, min: listed.len() as u32, max: listed.len() as u32, eligible: listed.clone() }],
                may_shuffle: false,
            };
            // Unanswered yet, the run goes on with the order they arrived in and is replayed with the answer (`Cx::ask_core`).
            let order = match cx.ask_rule(owner, ask) {
                Ok(Some(Answer::Placements { placements, .. })) => placements.into_iter().next().unwrap_or_default(),
                _ => continue,
            };
            if order == listed || order.len() != listed.len() || !listed.iter().all(|id| order.contains(id)) {
                continue;
            }
            for &card in &listed {
                cx.st().zone_remove(library, card);
            }
            // The places ascending, each filled in turn: every card goes back to a place one of them held.
            for (&at, &card) in places.iter().zip(&order) {
                cx.st().zone_insert(library, at, card);
            }
            // A library whose top is revealed shows the card now on top (CR 401.5).
            crate::library_visibility::sync(cx);
        }
    }
}

/// "Reorder your graveyard at random" (CR 404.2): the order of `player`'s graveyard is drawn from the game's own generator, the
/// cards staying the objects they are. Only while something of the game reads a graveyard's order, as `arrange_graveyards`
/// asks only then: otherwise no order can be told from another, and no draw is made.
pub fn reorder_graveyard_at_random(cx: &mut Cx, player: PlayerId) {
    if !cx.s().in_game(player) || !graveyard_order_read(cx) || crate::speculate::graveyard_order_unread(cx) {
        return;
    }
    let zone = Zone::graveyard(player);
    let mut cards = cx.s().zone(zone).to_vec();
    for i in (1..cards.len()).rev() {
        let j = random_below(cx, i as u32 + 1) as usize;
        cards.swap(i, j);
    }
    for &card in &cards {
        cx.st().zone_remove(zone, card);
    }
    for &card in &cards {
        cx.st().zone_push(zone, card);
    }
}

/// "If an effect or rule puts two or more cards into the same graveyard at the same time, the owner of those cards may
/// arrange them in any order" (CR 404.3): every simultaneous move into graveyards comes through here (`move_together`), the
/// cards already in place in the order the move listed them, `binned` by the graveyard's player. Each owner with two or more
/// of them is asked, in APNAP order (CR 101.4), with the rules' own ordering question (`DestinationKind::GraveyardOrder`,
/// the cards listed top first, so that answering them as listed keeps the order they arrived in), and they are rearranged
/// as answered before the move is announced: nothing sees them in any other order.
///
/// Asked only while the order can be told apart: while some object of the game reads a graveyard's order
/// (`graveyard_order_read`). Without one, no order of these cards is distinguishable from any other by anything that can
/// happen in the game, so the order they arrived in is as good as any their owner could choose, and no game pays a prompt
/// for it - as several effects that each prevent all of some damage are not ordered (`replace::prevents_all`).
fn arrange_graveyards(cx: &mut Cx, binned: &[(PlayerId, ObjectId)]) {
    if !graveyard_order_read(cx) || crate::speculate::graveyard_order_unread(cx) {
        return;
    }
    let players: Vec<PlayerId> = cx.s().apnap().collect();
    for owner in players {
        let arrived: Vec<ObjectId> = binned.iter().filter(|&&(p, _)| p == owner).map(|&(_, c)| c).collect();
        if arrived.len() < 2 {
            continue;
        }
        // Top first: the last to arrive is on top.
        let listed: Vec<ObjectId> = arrived.iter().rev().copied().collect();
        let source = match cx.cause() {
            Cause::Spell(spell) => spell,
            Cause::Ability { source, .. } => source,
            _ => listed[0],
        };
        let ask = RequestKind::DistributeCards {
            source,
            cards: listed.clone(),
            destinations: vec![Destination { kind: DestinationKind::GraveyardOrder, min: 0, max: u32::MAX, eligible: listed.clone() }],
            may_shuffle: false,
        };
        // Unanswered yet, the run goes on with the order they arrived in and is replayed with the answer (`Cx::ask_core`).
        let order = match cx.ask_rule(owner, ask) {
            Ok(Some(Answer::Placements { placements, .. })) => placements.into_iter().next().unwrap_or_default(),
            _ => continue,
        };
        if order == listed || order.len() != listed.len() {
            continue;
        }
        let zone = Zone::graveyard(owner);
        for &card in &arrived {
            cx.st().zone_remove(zone, card);
        }
        for &card in order.iter().rev() {
            cx.st().zone_push(zone, card);
        }
    }
}

/// Whether anything in the game can read the order of a graveyard (CR 404.2): an object, in any zone or outside the game,
/// that is - or once was, or is a copy of - a card whose text reads it (`CardDef::reads_graveyard_order`). Every object the
/// game has had keeps its row, and nothing enters a game but from its players' cards and what they create, so this is
/// every card that could ever look.
fn graveyard_order_read(cx: &Cx) -> bool {
    let cards = cx.cards();
    cx.s().objects.iter().any(|o| cards.get(o.card).reads_graveyard_order || cards.get(cards.current(o)).reads_graveyard_order)
}

/// Whether `attach` would attach `attachment` to `host` now (CR 701.3a-b): both are the permanents they were on the
/// battlefield, it is not already attached there, and the host is one it could legally be attached to (`host_allows`).
pub fn attachable(cx: &Cx, attachment: ObjectId, host: ObjectId) -> bool {
    attachable_how(cx, attachment, host, crate::attach::How::Attaching)
}

fn attachable_how(cx: &Cx, attachment: ObjectId, host: ObjectId, how: crate::attach::How) -> bool {
    live(cx.s(), attachment)
        && cx.s().obj(attachment).zone.is(ZoneKind::Battlefield)
        && cx.s().obj(attachment).attached_to != Some(host)
        && crate::attach::host_allows_how(cx, attachment, host, how)
        && cx.s().obj(host).zone.is(ZoneKind::Battlefield)
}

/// Attaches Auras and Equipment to permanents (CR 701.3a), each of `attaching` an attachment and its host, together: `Game::attach_all`.
/// Nothing happens to one that could not be attached there (CR 701.3b) or already is (`attachable`), judged of each before any is
/// attached. Attaching reassigns its timestamp (CR 701.3c, 613.7e), in the order they are named, and each has become attached
/// (`Event::Attached`); whether any did.
pub fn attach_all(cx: &mut Cx, attaching: &[(ObjectId, ObjectId)]) -> bool {
    attach_all_how(cx, attaching, crate::attach::How::Attaching)
}

fn attach_all_how(cx: &mut Cx, attaching: &[(ObjectId, ObjectId)], how: crate::attach::How) -> bool {
    let attaching: Vec<(ObjectId, ObjectId)> = attaching.iter().copied().filter(|&(attachment, host)| attachable_how(cx, attachment, host, how)).collect();
    // Moving one off what it was on unattaches it from that first (CR 701.3d).
    let left: Vec<Event> = attaching.iter().filter_map(|&(attachment, _)| {
        let from = cx.s().obj(attachment).attached_to?;
        (live(cx.s(), from) && cx.s().obj(from).zone.is(ZoneKind::Battlefield)).then_some(Event::Unattached { attachment, from, equipped_left: false, enchanted_left: false })
    }).collect();
    emit_together(cx, &left);
    for &(attachment, host) in &attaching {
        cx.st().update_obj(attachment, |o| o.attached_to = Some(host));
        cx.st().give_new_timestamp(attachment);
    }
    as_attached_together(cx, attaching.iter().map(|&(attachment, _)| attachment));
    let became: Vec<Event> = attaching.iter().map(|&(attachment, host)| Event::Attached { attachment, to: Target::Object(host), together: false, entering: false }).collect();
    emit_together(cx, &became);
    !attaching.is_empty()
}

/// `as_attached` of what has just become attached together: what its "as this becomes attached" abilities ask is asked of their
/// controllers in turn order (CR 101.4), of one player's in the order given.
fn as_attached_together(cx: &mut Cx, permanents: impl Iterator<Item = ObjectId>) {
    let mut asking: Vec<(ObjectId, PlayerId)> = permanents
        .map(|id| (id, cx.s().obj(id)))
        .filter(|(_, obj)| obj.attached_to.is_some() && cx.cards().texts(cx.s(), obj).any(|card| cx.card(card).as_attached.is_some()))
        .map(|(id, obj)| (id, obj.controller))
        .collect();
    if asking.len() > 1 {
        let order: Vec<PlayerId> = cx.s().apnap().collect();
        asking.sort_by_key(|&(_, controller)| order.iter().position(|&p| p == controller));
    }
    for (attachment, _) in asking {
        as_attached(cx, attachment);
    }
}

/// `attachment` has just become attached to a permanent, or has just entered attached to one (CR 301.5e, 303.4f): its "as this
/// becomes attached" ability is applied (`CardDef::as_attached`), unless it has lost all its abilities (CR 613.1f), before
/// anything is told of it. Its controller is the ability's "you" (CR 109.5). A question of it not answered yet stays pending: the
/// run goes on without the choice, is abandoned, and is replayed with the answer (`Cx::ask_core`).
fn as_attached(cx: &mut Cx, attachment: ObjectId) {
    let Some(host) = cx.s().obj(attachment).attached_to else { return };
    if cx.lost_all_abilities(attachment) {
        return;
    }
    let texts: Vec<(CardId, Option<Linked>)> = cx.cards().texts_linked(cx.s(), attachment).collect();
    for (face, by) in texts {
        if let Some(apply) = cx.cards().get(face).as_attached {
            let controller = cx.s().obj(attachment).controller;
            let asker = Asker::rule(cx.cards(), cx.s(), attachment, controller, by, face, RuleList::AsAttached, 0);
            // Its own text as it is now, though another object attaches it, and its controller's doing.
            if cx.acting_as(controller, |cx| cx.own_text(false, |cx| apply(cx, &asker, host))).is_err() {
                return;
            }
        }
    }
}

/// Announces `events`, which happened together: one alone as any event is, two or more as a batch (CR 603.2c).
fn emit_together(cx: &mut Cx, events: &[Event]) {
    match *events {
        [] => {}
        [event] => cx.emit(event),
        _ => cx.emit_batch(events, None),
    }
}

/// `attach_all` of one attachment.
pub fn attach(cx: &mut Cx, attachment: ObjectId, host: ObjectId) -> bool {
    attach_all(cx, &[(attachment, host)])
}

/// `attach` of an Equipment to `host` "as though [it] were a creature" (`Game::attach_as_though_to_a_creature`).
pub fn attach_as_though_to_a_creature(cx: &mut Cx, attachment: ObjectId, host: ObjectId) -> bool {
    attach_all_how(cx, &[(attachment, host)], crate::attach::How::AttachingAsThoughToACreature)
}

/// Attaches an Aura to a player (CR 701.3a), as `attach` does to a permanent: not one they already are enchanted by, and not
/// where they are no legal player for it to enchant (CR 701.3b, `player_allows`).
pub fn attach_to_player(cx: &mut Cx, aura: ObjectId, player: PlayerId) -> bool {
    let here = live(cx.s(), aura) && cx.s().obj(aura).zone.is(ZoneKind::Battlefield) && cx.s().obj(aura).attached_player != Some(player);
    if !here || !cx.chars(aura).has_subtype(Subtype::Aura) || !crate::attach::player_allows(cx, aura, player) {
        return false;
    }
    // Moving it off a permanent unattaches it from that first (CR 701.3d). Nothing asks about one that leaves a player.
    if let Some(old) = cx.s().obj(aura).attached_to
        && live(cx.s(), old)
        && cx.s().obj(old).zone.is(ZoneKind::Battlefield)
    {
        cx.emit(Event::Unattached { attachment: aura, from: old, equipped_left: false, enchanted_left: false });
    }
    cx.st().update_obj(aura, |o| (o.attached_to, o.attached_player) = (None, Some(player)));
    cx.st().give_new_timestamp(aura);
    cx.emit(Event::Attached { attachment: aura, to: Target::Player(player), together: false, entering: false });
    true
}

/// What a permanent that has just entered the battlefield entered attached to (CR 303.4f, 301.5e): its `Event::Attached`,
/// recorded after its `ZoneChange`.
fn entered_attached(cx: &Cx, id: ObjectId) -> Option<Event> {
    let o = cx.s().obj(id);
    let to = match (o.attached_to, o.attached_player) {
        (Some(host), _) => Target::Object(host),
        (None, Some(p)) => Target::Player(p),
        (None, None) => return None,
    };
    Some(Event::Attached { attachment: id, to, together: false, entering: true })
}

/// A state-based action takes `attachment` off what it is attached to (CR 704.5n, 704.5p): `unattach`, and a bestowed Aura attached to
/// nothing already is a creature again too (CR 702.103f).
pub(crate) fn come_off(cx: &mut Cx, attachment: ObjectId) {
    unattach(cx, attachment);
    if live(cx.s(), attachment) && cx.s().obj(attachment).bestowed {
        cx.st().update_obj(attachment, |o| o.bestowed = false);
    }
}

/// Unattaches an Aura or Equipment (CR 701.3d); it stays where it is. A bestowed Aura ceases to be bestowed (CR 702.103f). One
/// attached to a player leaves them without an event, which names a permanent it became unattached from.
pub fn unattach(cx: &mut Cx, attachment: ObjectId) {
    if !live(cx.s(), attachment) {
        return;
    }
    let Some(host) = cx.s().obj(attachment).attached_to else {
        if cx.s().obj(attachment).attached_player.is_some() {
            cx.st().update_obj(attachment, |o| o.attached_player = None);
            settle_at_once(cx);
            cx.state_changed();
        }
        return;
    };
    // A host that has already left was unattached from as it left, and announced then. Announced before it happens: what
    // triggers on it looks back on the game as it was just before (CR 603.10c), still attached.
    if live(cx.s(), host) && cx.s().obj(host).zone.is(ZoneKind::Battlefield) {
        cx.emit(Event::Unattached { attachment, from: host, equipped_left: false, enchanted_left: false });
    }
    cx.st().update_obj(attachment, |o| (o.attached_to, o.bestowed) = (None, false));
    // The board changed after the event was announced: what "for as long as" durations (CR 611.2b) and control (CR 613.1b)
    // say of it is settled now, and the state triggers asked (CR 603.8), as an event would have.
    settle_at_once(cx);
    cx.state_changed();
}

/// Exiles cards with a permanent's ability (CR 607.2a, 610.3), linking each to it and to where it came from.
pub fn exile_with(cx: &mut Cx, cards: &[ObjectId], by: Linked, until_leaves: bool) -> Vec<ObjectId> {
    exile_linked(cx, None, cards, by, until_leaves, false)
}

/// `exile_with`, done by `player` and not by the resolving ability's controller (`Game::exile_with_by`).
pub fn exile_with_by(cx: &mut Cx, player: PlayerId, cards: &[ObjectId], by: Linked) -> Vec<ObjectId> {
    exile_linked(cx, Some(player), cards, by, false, false)
}

/// `exile_with`, or with `face_down` the exile `exile_face_down` makes, by `player` where the text names who exiles.
fn exile_linked(cx: &mut Cx, player: Option<PlayerId>, cards: &[ObjectId], by: Linked, until_leaves: bool, face_down: bool) -> Vec<ObjectId> {
    // CR 610.3b: the duration has ended before the exile began, so nothing is exiled. A permanent phased out has not left
    // (CR 702.26d).
    if until_leaves && !crate::phasing::still_on_battlefield(cx.s(), by.object) {
        return Vec::new();
    }
    crate::given::linked(cx, by);
    // Only what is still the object it was is exiled (CR 400.7), so each new object is read with the zone it came from.
    let return_by = cx.acting_player();
    let cards = match player {
        Some(player) => live_ones(cx, cards).into_iter().filter(|&id| exilable_by(cx, player, id)).collect(),
        None => exilable_ones(cx, cards),
    };
    let from: Vec<Zone> = cards.iter().map(|&c| cx.s().obj(c).zone).collect();
    let moves: Vec<Moving> = cards.iter().map(|&c| Moving { face_down, ..Moving::to(c, Zone::exile(cx.s().obj(c).owner)) }).collect();
    let new = move_together(cx, &moves, ZoneReason::Exile);
    // Each card a merged permanent became is exiled with it as well (CR 731.3c: "the same actions are taken upon each").
    for (&card, from) in cards.iter().zip(from) {
        for n in Query::became_all(&*cx, card) {
            if cx.s().obj(n).zone.is(ZoneKind::Exile) {
                cx.st().update_obj(n, |o| o.exiled = Some(ExileLink { return_by: until_leaves.then_some(return_by).flatten(), ..ExileLink::new(by, from, until_leaves) }));
            }
        }
    }
    new
}

/// Links cards already in exile to `by` (CR 607.2a): `Game::link_exiled`, for the exiled cards used to craft a permanent
/// (CR 702.167c). Each keeps the zone it came from; none is "until" anything.
pub fn link_exiled(cx: &mut Cx, cards: &[ObjectId], by: Linked) {
    crate::given::linked(cx, by);
    for &c in cards {
        if live(cx.s(), c) && cx.s().obj(c).zone.is(ZoneKind::Exile) {
            let from = cx.s().obj(c).exiled.map_or(cx.s().obj(c).zone, |l| l.from);
            cx.st().update_obj(c, |o| o.exiled = Some(ExileLink::new(by, from, false)));
        }
    }
}

/// Exiles a spell card encoded on a creature (CR 702.99a, 702.99b): exiled linked to it, and marked as encoded there.
pub fn encode(cx: &mut Cx, card: ObjectId, creature: ObjectId) -> Option<ObjectId> {
    // Encoded on the creature, not exiled by an ability of its own: what is linked to it is the encoding, which no ability
    // of the creature reads but cipher's (`ExileLink::encoded`), named by the card encoded.
    let text = cx.g.cards.linked_card(cx.s().obj(card).card);
    let new = *exile_with(cx, &[card], Linked { object: creature, text, acquired: Acquired::OWN }, false).first()?;
    if !cx.s().obj(new).zone.is(ZoneKind::Exile) {
        return None;
    }
    cx.st().update_obj(new, |o| {
        if let Some(link) = &mut o.exiled {
            link.encoded = true;
        }
    });
    Some(new)
}

/// Exiles cards together face down (CR 406.3, 708.2): linked to `by` when an ability exiled them (CR 607.2a). No player
/// may look at one, wherever it came from - its owner's hand and the battlefield included - until an instruction allows it (CR 406.3):
/// `look_at`, `controller_may_look`, or its being foretold (CR 702.143a, `Game::allow_play`).
pub fn exile_face_down(cx: &mut Cx, cards: &[ObjectId], by: Option<Linked>) -> Vec<ObjectId> {
    let cards = &exilable_ones(cx, cards)[..];
    let new = match by {
        Some(by) => exile_linked(cx, None, cards, by, false, true),
        None => {
            let moves: Vec<Moving> = cards.iter().map(|&c| Moving { face_down: true, ..Moving::to(c, Zone::exile(cx.s().obj(c).owner)) }).collect();
            move_together(cx, &moves, ZoneReason::Exile)
        }
    };
    for &n in &new {
        if cx.s().obj(n).zone.is(ZoneKind::Exile) {
            cx.st().update_obj(n, |o| {
                o.face_down = true;
                o.seen_by = 0;
            });
        }
    }
    new
}

/// `player` looks at face-down cards in exile (CR 406.3): they may look at them from now on.
pub fn look_at(cx: &mut Cx, player: PlayerId, cards: &[ObjectId]) {
    for &c in cards {
        if live(cx.s(), c) {
            cx.emit(Event::Looked { player, card: c });
        }
        if live(cx.s(), c) && cx.s().obj(c).face_down && cx.s().obj(c).zone.is(ZoneKind::Exile) {
            cx.st().update_obj(c, |o| o.seen_by |= 1 << player.0);
        }
    }
}

/// Each of `cards` gains "The player who controls the permanent that exiled this card may look at this card in the exile zone"
/// (CR 702.75a): kept on its link (`ExileLink::controller_may_look`), and shown to who controls that permanent now.
pub fn controller_may_look(cx: &mut Cx, cards: &[ObjectId]) {
    for &c in cards {
        if !live(cx.s(), c) || !cx.s().obj(c).face_down || !cx.s().obj(c).zone.is(ZoneKind::Exile) {
            continue;
        }
        let Some(link) = cx.s().obj(c).exiled else { continue };
        cx.st().update_obj(c, |o| o.exiled = Some(ExileLink { controller_may_look: true, ..link }));
        hidden_shown_to_controller(cx, link.by);
    }
}

/// The cards `permanent` exiled that its controller may look at (`ExileLink::controller_may_look`) are ones that player may look
/// at from now on, whoever controls it later (CR 406.3): asked as a card gains that ability, and as the permanent comes under a
/// player's control (`write_controller`) or phases in (`phasing::phase_in`). A permanent that is not on the battlefield, one
/// phased out included (CR 702.26b), is controlled by no one. Recorded as a look, as every other is, which what a seat knows is
/// read from; no event is emitted, as for the change of control itself.
pub(crate) fn hidden_shown_to_controller(cx: &mut Cx, permanent: ObjectId) {
    let s = cx.s();
    if !live(s, permanent) || !s.obj(permanent).zone.is(ZoneKind::Battlefield) {
        return;
    }
    let player = s.obj(permanent).controller;
    let unseen = |&id: &ObjectId| {
        let o = s.obj(id);
        o.face_down && o.exiled.is_some_and(|l| l.controller_may_look && l.by == permanent) && o.seen_by & (1 << player.0) == 0
    };
    let cards: Vec<ObjectId> = s.seats().flat_map(|p| s.zone(Zone::exile(p)).iter().copied()).filter(unseen).collect();
    for card in cards {
        cx.record(Event::Looked { player, card });
        cx.st().update_obj(card, |o| o.seen_by |= 1 << player.0);
    }
}

/// `put_onto_battlefield_face_down_as` for several objects at once, each under the player given with it (CR 110.2a, 708.2a).
pub fn put_all_face_down_listed(cx: &mut Cx, under: &[(ObjectId, PlayerId)], values: CardId) -> R<Vec<Option<ObjectId>>> {
    debug_assert!(cx.card(values).face_down, "the characteristics of a face-down permanent");
    put_all_onto_battlefield_face_down_as(cx, under, values, false)
}

/// `put_all_face_down_listed`, the permanents entering tapped (CR 110.5b, 614.1).
pub fn put_all_face_down_listed_tapped(cx: &mut Cx, under: &[(ObjectId, PlayerId)], values: CardId) -> R<Vec<Option<ObjectId>>> {
    debug_assert!(cx.card(values).face_down, "the characteristics of a face-down permanent");
    put_all_onto_battlefield_face_down_as(cx, under, values, true)
}

/// Puts an object onto the battlefield face down (CR 708.3; manifest, CR 701.40a; cloak, CR 701.58a): it is turned face
/// down before it enters, so what replaces its entering judges the face-down permanent `how` lists (a nameless 2/2
/// creature, with ward {2} if cloaked), and its card's own "enters" replacements do not apply. The permanent, if it entered
/// face down; a card kept from entering or sent elsewhere keeps its own characteristics (CR 701.40f, 701.58f).
pub fn put_onto_battlefield_face_down(cx: &mut Cx, id: ObjectId, controller: PlayerId, how: FaceDown, tapped: bool) -> R<Option<ObjectId>> {
    Ok(put_all_onto_battlefield_face_down(cx, &[id], controller, how, tapped)?.first().copied().flatten())
}

/// `put_onto_battlefield_face_down` for several objects at once (CR 110.2a): they enter together, each face down, so each
/// sees the others enter (CR 603.6a). For each object, the permanent it became, or None if it did not enter face down.
pub fn put_all_onto_battlefield_face_down(cx: &mut Cx, ids: &[ObjectId], controller: PlayerId, how: FaceDown, tapped: bool) -> R<Vec<Option<ObjectId>>> {
    let objects: Vec<(ObjectId, PlayerId)> = ids.iter().map(|&id| (id, controller)).collect();
    put_all_onto_battlefield_face_down_under(cx, &objects, how, tapped)
}

/// `put_all_onto_battlefield_face_down`, each object under the player given with it (CR 101.4: what several players put onto the
/// battlefield in one instruction enters at the same time).
pub fn put_all_onto_battlefield_face_down_under(cx: &mut Cx, objects: &[(ObjectId, PlayerId)], how: FaceDown, tapped: bool) -> R<Vec<Option<ObjectId>>> {
    put_all_onto_battlefield_face_down_as(cx, objects, cx.cards().face_down_values(how), tapped)
}

/// `put_onto_battlefield_face_down`, the permanent being face down what the effect says it is (CR 708.2a): `values`, a definition
/// that is `CardDef::face_down`.
pub fn put_onto_battlefield_face_down_as(cx: &mut Cx, id: ObjectId, controller: PlayerId, values: CardId) -> R<Option<ObjectId>> {
    debug_assert!(cx.card(values).face_down, "the characteristics of a face-down permanent");
    Ok(put_all_onto_battlefield_face_down_as(cx, &[(id, controller)], values, false)?.first().copied().flatten())
}

fn put_all_onto_battlefield_face_down_as(cx: &mut Cx, under: &[(ObjectId, PlayerId)], values: CardId, tapped: bool) -> R<Vec<Option<ObjectId>>> {
    let values = Copiable { words: face_down_words(cx, values), ..Copiable::of(values) };
    // CR 708.2b: a face-down permanent can't be turned face down; an object that changed zones is no longer the one
    // chosen (CR 400.7).
    let moving: Vec<(ObjectId, PlayerId, Option<Copiable>)> = under
        .iter()
        .copied()
        .filter(|&(id, _)| live(cx.s(), id) && !cx.s().obj(id).zone.is(ZoneKind::Battlefield))
        .map(|(id, controller)| (id, controller, cx.s().obj(id).copy))
        .collect();
    for &(id, ..) in &moving {
        cx.st().update_obj(id, |o| o.copy = Some(values));
    }
    let objects: Vec<(ObjectId, PlayerId, bool)> = moving.iter().map(|&(id, controller, _)| (id, controller, tapped)).collect();
    // Judged face down: a card a static ability keeps from entering as the face-down card it now is does not move
    // (CR 701.40f, 701.58f), so each is found by what it became, not by its place among those that moved.
    put_onto_battlefield(cx, &objects, ZoneReason::Other)?;
    let mut entered: Vec<Option<ObjectId>> = vec![None; under.len()];
    for &(id, _, was) in &moving {
        let new = cx.s().obj(id).became.filter(|&new| cx.s().obj(new).zone.is(ZoneKind::Battlefield) && cx.s().obj(new).face_down);
        if new.is_none() && live(cx.s(), id) {
            cx.st().update_obj(id, |o| o.copy = was);
        }
        if let Some(at) = under.iter().position(|&(i, _)| i == id) {
            entered[at] = new;
        }
    }
    Ok(entered)
}

/// Turns `ids` face down together (CR 708.2a): each stays the permanent it was, with its counters, what is attached to it and its
/// controller, and is while face down what the effect says it is - `values`, a definition that is `CardDef::face_down` - its copiable
/// values, in layer 1b over its copy effects (CR 613.2b, 708.10). Each has a new timestamp (CR 613.7f), in the
/// order given (CR 613.7m, `Game::timestamp_order`). Nothing happens to one that
/// is face down already, whose characteristics stay as they are (CR 708.2b), nor to one that can't be turned face down
/// (`can_be_turned_face_down`). Nothing triggers on it, so no event tells of it, as of a door's locking. Those that were turned.
pub fn turn_face_down(cx: &mut Cx, ids: &[ObjectId], values: CardId) -> Vec<ObjectId> {
    debug_assert!(cx.card(values).face_down, "the characteristics of a face-down permanent");
    let mut turning: Vec<ObjectId> = Vec::with_capacity(ids.len());
    for &id in ids {
        if !turning.contains(&id) && can_be_turned_face_down(cx, id) {
            turning.push(id);
        }
    }
    if turning.is_empty() {
        return turning;
    }
    let down = FaceDownAs::worded(values, face_down_words(cx, values));
    cx.instruction(
        |cx| {
            // "Until this creature is turned face down" (CR 611.2a).
            cx.st().effects_retain(|e| e.duration != Duration::UntilTurnedFaceDown || !turning.contains(&e.affected));
            for &id in &turning {
                cx.st().update_obj(id, |o| {
                    o.face_down = true;
                    o.marks.face_down_as = Some(down);
                });
                // CR 731.2f: each face-up component of a merged permanent is turned face down with it.
                if let Some(mut merge) = cx.s().merge_of(id).cloned() {
                    merge.parts.iter_mut().for_each(|p| p.face_down = true);
                    cx.st().set_merge(id, merge);
                }
                cx.st().give_new_timestamp(id);
                note_statics(cx, id);
            }
            cx.state_changed();
        },
        |_| true,
    );
    turning
}

/// The words of the text making something face down as `values` (CR 612.1, 708.2a), where they change a subtype it says the object is;
/// printed otherwise, the values having no other word. Of a definition's one subtype it is only that change, whatever else was changed.
fn face_down_words(cx: &Cx, values: CardId) -> Words {
    let says = cx.card(values).subtypes;
    let words = creating_words(cx, None);
    let mut each = says.iter();
    match (each.next(), each.next()) {
        _ if words.subtypes(says) == says => Words::NONE,
        (Some(one), None) => Words::NONE.changed(Word::Subtype(one), Word::Subtype(words.subtype(one))),
        _ => words,
    }
}

/// Whether an effect can turn the object face down: a face-up permanent, but no double-faced one (CR 712.13), no meld card (CR
/// 713.7) and no merged permanent that contains a double-faced component (CR 731.2j) or is a melded pair.
pub(crate) fn can_be_turned_face_down(cx: &Cx, id: ObjectId) -> bool {
    let s = cx.s();
    if !live(s, id) {
        return false;
    }
    let obj = s.obj(id);
    let cards = cx.cards();
    let double_faced = |card: CardId| cards.backs[card.0 as usize].is_some();
    obj.zone.is(ZoneKind::Battlefield)
        && !obj.face_down
        && !obj.represented_double_faced(double_faced(obj.card))
        && (obj.token || cards.get(obj.card).meld.is_none())
        && s.merge_of(id).is_none_or(|m| !m.parts.iter().any(|p| p.melded || double_faced(p.card)))
}

/// `player` turns a face-down permanent face up (CR 701.40b, 708.2): it is the card it is, the same object (CR 708.8).
/// Nothing happens where a static ability says it can't be turned face up (CR 101.2, `CardDef::face_up_bans`).
/// `player` is the controller of the effect that turns it up; a special action, which has the X chosen for its cost, is
/// `turn_face_up_as`. An effect's: no cost was paid to turn it up, so the X of this turning up is 0 (CR 107.3i, 702.37f), whatever was
/// chosen for it earlier - as it was cast, or as its morph cost was paid before it was turned face down again.
pub fn turn_face_up(cx: &mut Cx, id: ObjectId, player: PlayerId) {
    turn_face_up_as(cx, id, player, false, 0);
}

/// `turn_face_up`, with a +1/+1 counter put on the permanent as it is turned face up where `megamorph` - its megamorph cost was
/// paid to turn it up (CR 702.37b) - applied while it is turned face up, not afterward (CR 708.11): what triggers on its being
/// turned face up sees the counter on it. `x` is the X chosen for the cost paid to turn it up (CR 702.37f), which the event carries:
/// `Obj::x` stays the X of the spell it was, for an enters ability of it that has yet to resolve (CR 107.3m).
pub fn turn_face_up_as(cx: &mut Cx, id: ObjectId, player: PlayerId, megamorph: bool, x: u32) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || !cx.s().obj(id).face_down {
        return;
    }
    // "Can't be turned face up" beats the rule or effect that would turn it up (CR 101.2, 708.7): it stays face down, and
    // as nothing would turn it face up, a cloaked instant or sorcery card is not revealed either (CR 701.58g).
    if crate::static_rules::cant_be_turned_face_up(cx, cx.cards(), id) {
        return;
    }
    // CR 701.40g, 701.58g: a manifested or cloaked instant or sorcery card that would turn face up is revealed by its
    // controller and left face down, and nothing that triggers on turning face up does.
    // CR 731.2g: so is a face-down merged permanent that contains an instant or sorcery card.
    let spell_card = |card: CardId| {
        let def = cx.cards().get(card);
        def.types.has(CardType::Instant) || def.types.has(CardType::Sorcery)
    };
    let merged_spell = cx.s().merge_of(id).is_some_and(|m| m.parts.iter().any(|p| !p.token && spell_card(p.card)));
    if spell_card(cx.s().obj(id).card) || merged_spell {
        let controller = cx.s().obj(id).controller;
        cx.emit(Event::Revealed { player: controller, card: id });
        return;
    }
    // Turned up it is its own card under whatever copy effects are on it (CR 708.8, 613.2b): the face-down values of layer
    // 1b no longer apply over them. It has a new timestamp (CR 613.7f), and so do the effects of its static abilities (CR
    // 613.7a): later than every effect already on it, which still applies (CR 708.8).
    cx.st().update_obj(id, |o| {
        o.face_down = false;
        o.marks.face_down_as = None;
    });
    // CR 731.2f: each face-down component of a merged permanent is turned face up with it, its own card under a face-up one too.
    if let Some(mut merge) = cx.s().merge_of(id).filter(|m| m.own_face_down.is_some() || m.parts.iter().any(|p| p.face_down)).cloned() {
        merge.own_face_down = None;
        merge.parts.iter_mut().for_each(|p| p.face_down = false);
        cx.st().set_merge(id, merge);
    }
    cx.st().give_new_timestamp(id);
    note_statics(cx, id);
    // CR 708.11: "As this permanent is turned face up" abilities it would have face up are applied while it is turned up. Read
    // from the permanent as it is now (the card it is, or what a copy effect makes it, CR 708.8), unless it has lost all its
    // abilities (CR 613.1f).
    // One that makes it a copy gives it that text's instead, to apply in turn (Vesuvan Shapeshifter's ruling): what is left of those it
    // had is no ability of it any more.
    let mut texts: std::collections::VecDeque<(CardId, Option<Linked>)> = cx.cards().texts_linked(cx.s(), id).collect();
    while let Some((face, by)) = texts.pop_front() {
        if let Some(as_turned_face_up) = cx.cards().get(face).as_turned_face_up
            && !cx.lost_all_abilities(id)
        {
            let copied = latest_copy_effect(cx, id);
            // The ability is the permanent's, so what it does is its controller's doing (CR 122.6a), whichever player's special
            // action or effect turns it up.
            let controller = cx.s().obj(id).controller;
            let doer = cx.doer.replace(controller);
            // Its own text as it is now, though an ability of the permanent's turns it up.
            let asker = Asker::rule(cx.cards(), cx.s(), id, controller, by, face, RuleList::AsTurnedFaceUp, 0);
            cx.own_text(false, |cx| as_turned_face_up(cx, &asker));
            cx.doer = doer;
            if latest_copy_effect(cx, id) != copied {
                texts = cx.cards().texts_linked(cx.s(), id).collect();
            }
        }
    }
    // Put by its own megamorph ability, the permanent's controller's (CR 122.6a), as it is turned face up.
    if megamorph {
        let controller = cx.s().obj(id).controller;
        counters::put(cx, id, CounterKind::PlusOne, 1, controller, counters::How::Effect);
    }
    cx.emit(Event::TurnedFaceUp { permanent: id, player, x });
}

/// The timestamp of the latest copy effect on the permanent (CR 613.7), if there is one.
fn latest_copy_effect(cx: &Cx, id: ObjectId) -> Option<u32> {
    cx.s().effects.iter().filter(|e| e.affected == id && matches!(e.kind, EffectKind::RestoreCopy { .. })).map(|e| e.timestamp).max()
}

/// CR 406.3a: a card exiled face down that is played is turned face up just before the player announces it (CR 601.2) or
/// plays it as a land (CR 305.1), so the spell or land it becomes is the card it is. (A card cast face down from exile
/// would be the exception, CR 708.4; nothing casts one face down from there.)
pub fn turn_up_to_play(cx: &mut Cx, card: ObjectId) {
    if cx.s().obj(card).face_down_card() {
        cx.st().update_obj(card, |o| o.face_down = false);
    }
}

/// Turns face up each of `cards` that is a face-down card in exile (CR 406.3), its link to what exiled it kept (CR 607.2a). An
/// object that has left exile is another by now (CR 400.7), so the old one is passed over.
pub fn turn_exiled_face_up(cx: &mut Cx, cards: &[ObjectId]) {
    for &card in cards {
        if is_live(cx, card) && cx.s().obj(card).zone.is(ZoneKind::Exile) {
            turn_up_to_play(cx, card);
        }
    }
}

/// The door whose half was cast, by the way it was cast (CR 709.3, 709.5d): none for anything but a split card's halves.
fn cast_door(way: u8) -> u8 {
    match way {
        WAY_SPLIT_LEFT => DOOR_LEFT,
        WAY_SPLIT_RIGHT => DOOR_RIGHT,
        _ => 0,
    }
}

/// The door the permanent the spell `spell` becomes enters with unlocked (CR 709.5d): of a Room spell - a card's, or a copy,
/// which has the choice of door the original had (CR 707.10) - the half it was cast as. No other spell has one.
fn spell_door(cards: &CardTable, spell: &Obj) -> u8 {
    if cards.get(spell.card).is_room() { cast_door(spell.cast_way) } else { 0 }
}

/// Unlocks a door of a Room (CR 709.5f): the permanent is given the half's unlocked designation, the same object
/// (CR 709.5c), and "when you unlock this door" triggers (CR 709.5h). Nothing if it is not a Room on the battlefield or
/// the door is already unlocked.
pub fn unlock_door(cx: &mut Cx, id: ObjectId, door: u8, player: PlayerId) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || cx.s().obj(id).marks.doors & door != 0 {
        return;
    }
    if !cx.card(cx.chars(id).card).is_room() {
        return;
    }
    cx.st().update_obj(id, |o| o.marks.doors |= door);
    // An unlocked door's static abilities are the permanent's now (CR 709.5, `CardTable::texts`).
    note_statics(cx, id);
    cx.emit(Event::DoorUnlocked { permanent: id, door, player });
}

/// Locks a door of a Room (CR 709.5g): the permanent loses the half's unlocked designation and is the same object (CR 709.5c), so
/// it has neither half's name, mana cost or rules text if no door is left unlocked (CR 709). Nothing if it is not a Room on the
/// battlefield or the door is already locked. Nothing triggers on it: only an unlock does (CR 709.5h).
pub fn lock_door(cx: &mut Cx, id: ObjectId, door: u8) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || cx.s().obj(id).marks.doors & door == 0 {
        return;
    }
    if !cx.card(cx.chars(id).card).is_room() {
        return;
    }
    cx.st().update_obj(id, |o| o.marks.doors &= !door);
    crate::given::sync(cx);
}

/// A card name, an object or a player chosen for a permanent as an ability of it resolves, or as it transforms (CR 607.2d,
/// 701.27i): kept by the permanent as the object it is now, so a new object it becomes has none (CR 400.7), and a later
/// choice of the same kind by the same ability replaces an earlier one. A resolving spell keeps one too, for the lasting rule it
/// makes (CR 611.2c): that rule asks as the spell it came from, which keeps it once the card has left the stack. Nothing if the
/// permanent is no longer on the battlefield, or the spell on the stack, but for one of the names an ability keeps every one of
/// (`Kept::Names`): the same ability activated or triggered before the permanent left asks which it has chosen as it resolves, being
/// linked to itself (CR 607.1c), so the permanent keeps those as it last was.
pub fn remember_chosen(cx: &mut Cx, by: Linked, value: Kept) {
    let id = by.object;
    let zone = cx.s().obj(id).zone;
    let left = !live(cx.s(), id) || !(zone.is(ZoneKind::Battlefield) || zone.is(ZoneKind::Stack));
    if left && !matches!(value, Kept::Names(_)) {
        return;
    }
    // Kept with the ability that chose it (CR 607.2d): only abilities linked to that one refer to it.
    crate::given::linked(cx, by);
    let mut choices = cx.s().obj(id).marks.choices;
    if choices.keep(by, value) {
        cx.st().update_obj(id, |o| o.marks.choices = choices);
        // What it chose may say what it has ("Koh has all activated and triggered abilities of the last chosen card").
        crate::given::sync(cx);
    }
}

/// CR 610.3: cards exiled "until [a permanent] leaves the battlefield" return, as a one-shot effect that follows the
/// event, to the zone they were exiled from; a permanent comes back under its owner's control (610.3c), all of them in one
/// move (610.3d). Carried out the moment the permanent leaves (`return_until_left`). Whether any did.
pub fn return_exiled(cx: &mut Cx) -> R<bool> {
    let mut due: Vec<(ObjectId, ExileLink)> = Vec::new();
    for p in cx.s().seats() {
        for &id in cx.s().zone(Zone::exile(p)) {
            if let Some(link) = cx.s().obj(id).exiled
                && link.until_leaves
                // Phasing out is no leaving (CR 702.26d; Teferi's Protection's ruling on Banishing Light).
                && !crate::phasing::still_on_battlefield(cx.s(), link.by)
            {
                due.push((id, link));
            }
        }
    }
    if due.is_empty() {
        return Ok(false);
    }
    let owner = |cx: &Cx, id: ObjectId| cx.s().obj(id).owner;
    let to_battlefield: Vec<(ObjectId, PlayerId, bool)> =
        due.iter().filter(|(_, l)| l.from.is(ZoneKind::Battlefield)).map(|&(id, _)| (id, owner(cx, id), false)).collect();
    let elsewhere: Vec<Moving> = due
        .iter()
        .filter(|(_, l)| !l.from.is(ZoneKind::Battlefield))
        .map(|&(id, l)| Moving::to(id, Zone::new(l.from.kind(), owner(cx, id))))
        .collect();
    // One move (CR 610.3d): the cards going back to a hand or a graveyard and the permanents entering arrive together.
    let actors: Vec<_> = due.iter().map(|&(id, link)| (id, link.return_by.map_or(PutBy::Rules, PutBy::Player))).collect();
    put_onto_battlefield_into(cx, elsewhere, &to_battlefield, ZoneReason::Other, &[], None, None, &[], &actors)?;
    // The return is one one-shot effect, created once (CR 610.3): the duration is over whether or not the card got where
    // it went. One that could not - an Aura with nothing to enchant (CR 303.4g), a move a replacement left in exile - stays
    // there as a card exiled with that permanent and nothing more, never returned again. Cleared once the moves are done,
    // so a return that stops for a question (an Aura's host, CR 303.4f) is the same return when it goes on.
    for &(id, _) in &due {
        if live(cx.s(), id) && cx.s().obj(id).zone.is(ZoneKind::Exile) {
            cx.st().update_obj(id, |o| {
                if let Some(link) = &mut o.exiled {
                    link.until_leaves = false;
                }
            });
        }
    }
    Ok(true)
}

/// CR 610.3, 610.4: "A second one-shot effect is created immediately after the specified event": what was exiled "until [a
/// permanent] leaves the battlefield" returns (`return_exiled`), and what phased out until then phases in
/// (`phasing::phase_in_returning`), the moment that permanent has left - a move off the battlefield (`move_together`) or
/// its owner leaving the game (`leave_game`) - whatever is under way: a cost being paid (CR 601.2g-h), a spell or ability
/// resolving (CR 608.2). Neither is a triggered ability or a state-based action, so neither waits for a player to receive
/// priority or for the next check. A state-based check is one event (CR 704.3): its returns are held until all of it is
/// performed, the losers gone with it, and then made together, before the next check (CR 610.3d, 610.4d;
/// `settle::state_based_actions`). The returns go on until none is due: one that makes another such permanent leave (an
/// "as enters" sacrifice) is followed by the returns that leaving makes due.
///
/// A return can ask a question - the permanent an Aura returns attached to (CR 303.4f), an "as [this] enters" choice - and
/// the operation it follows has no suspension to give back. The question waits on the frame, and the run goes on and is
/// wound back to it and redone with the answer (`Game::run`), as one a replacement effect asks mid-move is; nothing more
/// is returned while it waits. Outside a run (a rules test's bare `Cx`, a concession between runs) no one could be asked,
/// so the returns are left to the next settling, which carries them out first, before the state triggers and the
/// state-based actions look at the board (`settle::settle`).
pub fn return_until_left(cx: &mut Cx) {
    if cx.s().returning.get() || cx.s().agenda.get(cx.frame).is_none_or(|f| f.pending.is_some()) {
        return;
    }
    // A question asked stops it: the run is redone with its answer, and the rest is returned then.
    while let Ok(true) = returns_due(cx) {}
}

/// The returns due now (CR 610.3, 610.4) carried out once, the exiled cards' (`return_exiled`) and the phased-out
/// permanents' (`phasing::phase_in_returning`): whether any was. The moves they make look for no returns of their own
/// (`GameState::returning`, held for the length of this and lowered however it ends, a host that catches a panic going
/// on with the game). `return_until_left` goes round it; settling asks it as a backstop (`settle::settle`).
pub fn returns_due(cx: &mut Cx) -> R<bool> {
    let held = cx.s().returning.replace(true);
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let returned = return_exiled(&mut *cx)?;
        Ok(crate::phasing::phase_in_returning(&mut *cx) || returned)
    }));
    cx.s().returning.set(held);
    match done {
        Ok(done) => done,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

pub fn move_to(cx: &mut Cx, id: ObjectId, to: Zone) -> ObjectId {
    move_to_for(cx, id, to, ZoneReason::Other)
}

/// `move_to`, for a reason. The new object; `id` itself when nothing moved - it had already changed zones or ceased to exist
/// (CR 400.7), or a replacement kept it where it is.
pub fn move_to_for(cx: &mut Cx, id: ObjectId, to: Zone, reason: ZoneReason) -> ObjectId {
    move_together(cx, &[Moving::to(id, to)], reason).first().copied().unwrap_or(id)
}

/// The entering replacements an object about to enter has of its own (CR 614.12), applied to `entering`.
///
/// Which of them apply is judged on the permanent as it would exist on the battlefield (`as_it_would_exist`): one that would
/// have lost all its abilities there (Humility, Dress Down) or the abilities of its rules text (CR 305.7: a nonbasic land
/// under Blood Moon, Blood Moon's ruling) has none of its own "enters tapped", "enters with" and "as this enters"
/// replacements, nor daybound's "enters transformed" - a Walking Ballista enters with no counters, a Clone copies nothing.
///
/// The object that will become the permanent is one nothing here may choose to move (CR 614.13a, `GameState::moving_together`),
/// with any others of its move its caller has listed.
///
/// Each is read in its own text, the permanent's: not in that of an ability of the card that puts it there (CR 612.3), which may
/// be another's (the unearth Sedris, the Traitor King gives a Phantasmal Image).
pub fn prepare_entry(cx: &mut Cx, entering: &mut Entering) -> R<()> {
    let listed = cx.s().moving_together.borrow().len();
    for id in [Some(entering.object), entering.melded].into_iter().flatten() {
        if !moves_already(cx, id) {
            cx.s().moving_together.borrow_mut().push(id);
        }
    }
    let prepared = cx.own_text(false, |cx| prepare_own_entry(cx, entering));
    cx.s().moving_together.borrow_mut().truncate(listed);
    prepared
}

/// `prepare_entry`, what moves with it listed.
fn prepare_own_entry(cx: &mut Cx, entering: &mut Entering) -> R<()> {
    // What an attempt that came to nothing noted of it is no part of this one.
    let object = entering.object;
    cx.g.next_texts.retain(|&(id, _, _)| id != object);
    // CR 111.8: a token that has left the battlefield can't come back onto it, so nothing of an entering is asked or applied
    // (the move that would follow keeps it where it is, `move_together`).
    if cx.s().obj(entering.object).left_battlefield_token() {
        return Ok(());
    }
    // CR 708.3: a face-down permanent has no abilities, so none of its card's "enters" replacements apply. What has other
    // permanents enter as a copy still does: it is a creature entering, and a copy face down (CR 708.10).
    if turned_face_down(cx, cx.s().obj(entering.object)).is_some() {
        if !entry_forbidden(cx, entering) {
            let mut applied = cx.lineage.clone();
            let under = entering.controller;
            enters_under_whom(cx, entering, false, false, &mut applied)?;
            if entering.controller == under || !entry_forbidden(cx, entering) {
                enter_as_copies(cx, entering, false, &mut applied)?;
            }
        }
        return Ok(());
    }
    // CR 614.17c-d: a permanent a static ability keeps from entering, as it would exist so far, can't: no replacement effect
    // that modifies how it enters applies to it, and none of their choices is asked. Its caller sees it can't enter
    // (`entry_forbidden`) once this returns.
    if entry_forbidden(cx, entering) {
        return Ok(());
    }
    // Most positions have no static ability that could take an entering permanent's abilities: then it has its own. Its
    // own static abilities count among them (a "loses all abilities" or land-type-setting ability it would have there).
    let own = cx.cards().get(cx.cards().half_up(cx.cards().face(cx.s().obj(entering.object).card, entering.transformed), entering.flipped));
    let may_lose = layers::abilities_may_be_lost(cx.cards(), cx.s())
        || own.statics.iter().any(|s| s.loses_all || s.sets_land_subtypes)
        || entering.copy.is_some_and(|c| cx.card(c.card).statics.iter().any(|s| s.loses_all || s.sets_land_subtypes))
        || entering.becomes.is_some_and(|b| b.what.loses_other_abilities);
    // So do the effects a resolved spell or ability had on it as a permanent spell, which the permanent it becomes keeps
    // (CR 400.7a): one that took its abilities, or set its land subtypes (CR 305.7) - looked for only where it has a
    // replacement of its own to lose.
    let lost = |cx: &mut Cx, entering: &Entering| lost_as_it_enters(cx, entering, may_lose);
    // CR 616.1b: before the copies, those that have it enter under another player's control: that of the text it would have now
    // (and then that of each thing it becomes a copy of, CR 616.1f: `enter_as_copies`), and those of lasting effects, each of
    // which applies once (CR 614.5, `applied`).
    let mut applied = cx.lineage.clone();
    let under = entering.controller;
    enters_under_whom(cx, entering, may_lose, true, &mut applied)?;
    // Judged again under that player (CR 614.17d).
    if entering.controller != under && entry_forbidden(cx, entering) {
        return Ok(());
    }
    if !enter_as_copies(cx, entering, may_lose, &mut applied)? {
        return Ok(());
    }
    copy_effects_counters(cx, entering);
    // CR 616.1d, 702.145b: then, at night, daybound has a permanent represented by a double-faced card enter transformed -
    // judged on the copy it now enters as, if any (the example under CR 701.27j: a double-faced card entering at night as a
    // copy of a daybound creature enters transformed). Daybound only ever turns it over: a face an instruction or CR 707.8a
    // gave it stays.
    if !entering.transformed && enters_by_daybound(cx, entering, may_lose) {
        entering.transformed = true;
        // Judged again as that face (CR 614.17d).
        if entry_forbidden(cx, entering) {
            return Ok(());
        }
    }
    choose_protector(cx, entering)?;
    // The other replacements of the one text it enters with (CR 616.1e): its face's, or, where a copy effect is over it (its copy
    // replacement made it a copy, or it was made as one), its copy's (CR 707.9a) - a copy of a kicked permanent was never kicked itself
    // (CR 702.33d). A double-faced token's own copy values are its faces, whose own replacements are the face's (CR 707.8a). Applied with
    // the other replacements that modify how it enters, in the order its controller chooses (CR 616.1, `entry_replacements`).
    let card = entering_card(cx, entering);
    // An exception of that copy may add a text with one ("except it has vanishing 3", CR 707.9a, 702.63a), applied with it.
    let has_own = text_enters(cx, entering).next().is_some() || exception_enters(cx, entering).next().is_some();
    if has_own && !lost(cx, entering) {
        own_to_apply(entering, card);
    }
    // Read ahead's choice is judged on what it now enters as: its face, or the copy it enters as. Riot's is not made here:
    // its replacement is ordered with the others that modify how it enters (`entry_replacements`, `apply_riot`).
    choose_read_ahead(cx, entering, may_lose)
}

/// Applies a replacement of whose control it enters under to the entry (CR 616.1b, `CardDef::enters_under`): under whom, and
/// nothing else, is its to change.
fn apply_entering_under(cx: &mut Cx, entering: &mut Entering, enters_under: Enters) -> R<()> {
    let before = *entering;
    enters_under(cx, entering)?;
    if layers::verifying() && (Entering { controller: before.controller, ..*entering }) != before {
        panic!("{}'s `CardDef::enters_under` changed more than whose control it enters under", cx.cards().get(entering_card(cx, &before)).name);
    }
    Ok(())
}

/// Applies the replacement the text it would have now has of whose control it enters under (CR 616.1b, `CardDef::enters_under`), if any.
fn its_text_enters_under(cx: &mut Cx, entering: &mut Entering, may_lose: bool) -> R<()> {
    let own = entering_texts(cx, entering).find_map(|(text, _)| cx.cards().get(text).enters_under);
    match own {
        Some(under) if !lost_as_it_enters(cx, entering, may_lose) => apply_entering_under(cx, entering, under),
        _ => Ok(()),
    }
}

/// Applies every replacement of whose control it enters under (CR 616.1b): its own text's, where `own` says that has not had its
/// turn, and those of lasting effects not yet `applied` (`GrantedReplacementDef::whose_control`: Gather Specimens), judged on it as
/// it would exist under the player it would enter under so far (CR 614.12), who chooses among several (CR 616.1).
fn enters_under_whom(cx: &mut Cx, entering: &mut Entering, may_lose: bool, mut own: bool, applied: &mut Vec<replace::Applied>) -> R<()> {
    if !replace::whose_control_may_change(cx, ReplacementKind::ZoneChange) {
        return if own { its_text_enters_under(cx, entering, may_lose) } else { Ok(()) };
    }
    loop {
        let card = entering_card(cx, entering);
        own = own && cx.cards().get(card).enters_under.is_some() && !lost_as_it_enters(cx, entering, may_lose);
        let would = as_it_would_exist(cx, entering);
        let outer = cx.entering.replace(would);
        let moving = Moving { entering: Some(*entering), ..Moving::to(entering.object, Zone::BATTLEFIELD) };
        let (_, change) = moving_proposal(cx, moving, ZoneReason::Other);
        let next = replace::next_whose_control(cx, &Proposal::ZoneChange(change), own.then_some((entering.object, card)), applied);
        cx.entering = outer;
        match next {
            None => return Ok(()),
            Some(replace::WhoseControl::Own) => {
                own = false;
                its_text_enters_under(cx, entering, may_lose)?;
            }
            Some(replace::WhoseControl::Player { under, .. }) => entering.controller = under,
        }
    }
}

/// Whether the permanent `entering` describes would have lost its abilities on the battlefield (`as_it_would_exist`), its own
/// "enters" replacements among them. `may_lose`: a static ability could take them there (`prepare_own_entry`); what a resolved
/// spell or ability did to it as a permanent spell (CR 400.7a) is looked for here.
fn lost_as_it_enters(cx: &mut Cx, entering: &Entering, may_lose: bool) -> bool {
    (may_lose || spell_changed(cx, entering, |k| matches!(k, EffectKind::LoseAllAbilities | EffectKind::SetLandType(_))))
        && as_it_would_exist(cx, entering).lost
}

/// A replacement effect that has a permanent enter as a copy (CR 616.1c).
#[derive(Clone, Copy)]
enum CopyEntry {
    /// That of the text it would have (`CardDef::enters_as_copy`).
    Own(Enters),
    /// Another permanent's static ability (`CardDef::enter_as_copy_rules`), and what it has it enter as a copy of.
    Rule(crate::static_rules::CopyEntryRule, ObjectId),
    /// A resolved spell's or ability's "the next time" (`EffectKind::NextEnterAsCopies`), and what it has it enter as a copy of.
    Next(cantrip_state::ContinuousEffect, CardId, ObjectId),
}

/// CR 616.1c, 616.1f: the replacements that have it enter as a copy apply first, one after another, until none is left: that of
/// the text it would have, those of other permanents' static abilities ("Creatures you control enter as a copy of this
/// creature": Essence of the Wild), and those a resolved spell or ability made for the next entry (Mystic Reflection), its controller
/// choosing which is next while there are several (CR 616.1, `next_copy_entry`).
///
/// The text's own is its face's (Clone's, `CardDef::enters_as_copy`), the face that would be up as nothing has turned it over
/// yet, or its copy's, where it is made as one (a token copy of a Clone) - and then that of what it has become a copy of (CR
/// 707.9a), judged on it as that copy (CR 614.12: "taking into account replacement effects that have already modified how it
/// enters"). Each copy effect brings it a replacement effect of its own, so another Clone's is a new one, even of a Clone
/// already copied: what has had its one opportunity (CR 614.5) is gone with the text it was part of. One that makes no copy -
/// declined, with nothing to copy, or not a copy effect at all (Primal Clay's) - has had it, and its text is still there.
///
/// A static ability's or a resolved effect's applies once (CR 614.5), and only where it does to the permanent as it then would exist: a Clever
/// Impersonator that already enters as a copy of an artifact is no creature entering.
///
/// False once a static ability keeps it from entering as what it has become (`entry_forbidden`): nothing more modifies its entry
/// (CR 614.17c). `may_lose` as `lost_as_it_enters` has it; `under` the effects of whose control it enters under that have applied
/// (`enters_under_whom`).
fn enter_as_copies(cx: &mut Cx, entering: &mut Entering, may_lose: bool, under: &mut Vec<replace::Applied>) -> R<bool> {
    let face = cx.cards().face(cx.s().obj(entering.object).card, entering.transformed);
    let rules = crate::static_rules::copy_entry_possible(cx);
    let next = cx.s().effects.iter().any(|e| matches!(e.kind, EffectKind::NextEnterAsCopies { .. }));
    let mut applied: Vec<crate::static_rules::CopyEntryRule> = Vec::new();
    // What an attempt that came to nothing noted of it is no part of this one.
    let object = entering.object;
    cx.g.next_copies.retain(|&(id, _)| id != object);
    let mut own_had_its_turn = false;
    loop {
        let own = entering_texts(cx, entering).find_map(|(text, _)| cx.cards().get(text).enters_as_copy).filter(|_| !own_had_its_turn);
        let own = own.filter(|_| !lost_as_it_enters(cx, entering, may_lose)).map(CopyEntry::Own);
        let mut found: Vec<CopyEntry> = own.into_iter().collect();
        if next {
            let would = as_it_would_exist(cx, entering).chars;
            if would.is(CardType::Creature) || would.is(CardType::Planeswalker) {
                found.extend(cx.s().effects.iter().filter_map(|e| match e.kind {
                    EffectKind::NextEnterAsCopies { card, original } if !cx.g.next_copies.contains(&(object, e.timestamp)) => {
                        Some(CopyEntry::Next(*e, card, original))
                    }
                    _ => None,
                }));
            }
        }
        if rules {
            let would = as_it_would_exist(cx, entering);
            let outer = cx.entering.replace(would);
            let theirs = crate::static_rules::copy_entry_rules(cx, entering);
            cx.entering = outer;
            found.extend(theirs.into_iter().filter(|(rule, _)| !applied.contains(rule)).map(|(rule, original)| CopyEntry::Rule(rule, original)));
        }
        let Some(next) = next_copy_entry(cx, entering, &found)? else { return Ok(true) };
        match next {
            CopyEntry::Own(enters_as_copy) => {
                let before = entering.copy.filter(|_| copy_over(cx, entering));
                own_had_its_turn = !apply_entering_as_copy(cx, entering, enters_as_copy)?;
                if own_had_its_turn {
                    continue;
                }
                if let Some(before) = before {
                    entering_keeps_colors(cx, entering, before, face);
                }
            }
            CopyEntry::Rule(rule, original) => {
                applied.push(rule);
                own_had_its_turn = false;
                entering.enter_as_copy_of(original, cantrip_api::Query::copiable_values(&*cx, original), CopyAlso::NONE);
            }
            CopyEntry::Next(effect, _, original) => {
                cx.g.next_copies.push((object, effect.timestamp));
                own_had_its_turn = false;
                entering.enter_as_copy_of(original, cantrip_api::Query::copiable_values(&*cx, original), CopyAlso::NONE);
            }
        }
        // The abilities it gained by the copy effect have the X they define, or 0 (CR 107.3j, an exception to 107.3i): not the X its
        // spell was cast with. Its copy effect's own X has been read by now (Altered Ego's counters, `CopyAlso::counters`).
        entering.x = 0;
        // What it has become a copy of may have it enter under another player's control (CR 616.1b, 616.1f), as may an effect that
        // applies to it only as that.
        enters_under_whom(cx, entering, may_lose, true, under)?;
        // Judged again on what it has become a copy of (CR 614.17d: a Clone entering as a copy of Dryad Arbor under Worms of
        // the Earth), which may have a copy replacement of its own still to come.
        if entry_forbidden(cx, entering) {
            return Ok(false);
        }
    }
}

/// The one of `found` applied next: its controller chooses where there are several (CR 616.1, 616.1c). Those of static abilities
/// and resolved effects that give the same copiable values are one choice, as each does the same whichever of them comes first.
fn next_copy_entry(cx: &mut Cx, entering: &Entering, found: &[CopyEntry]) -> R<Option<CopyEntry>> {
    let values = |entry: &CopyEntry| match *entry {
        CopyEntry::Own(_) => None,
        CopyEntry::Rule(_, original) | CopyEntry::Next(_, _, original) => Some(cantrip_api::Query::copiable_values(&*cx, original)),
    };
    let mut offered: Vec<CopyEntry> = Vec::with_capacity(found.len());
    for entry in found {
        if !offered.iter().any(|o| values(o) == values(entry)) {
            offered.push(*entry);
        }
    }
    if offered.len() < 2 {
        return Ok(offered.first().copied());
    }
    // Each by the object whose ability it is and the text that has it.
    let of = |entry: &CopyEntry| match *entry {
        CopyEntry::Own(_) => (entering.object, entering_card(cx, entering)),
        CopyEntry::Rule(rule, _) => (rule.source, rule.card),
        CopyEntry::Next(effect, card, _) => (effect.source, card),
    };
    let texts: Vec<(ObjectId, CardId, &'static str)> =
        offered.iter().map(of).map(|(id, card)| (id, card, replace::enters_hint(cx.cards().get(card)))).collect();
    // Two of the same card differ in the creature chosen for each (Mystic Reflection): the choice says which.
    let hints = offered
        .iter()
        .zip(&texts)
        .map(|(entry, &(_, _, hint))| match *entry {
            CopyEntry::Next(_, _, original) => match cx.chars(original).name {
                "" => format!("{hint} (Chosen: a creature with no name)").into(),
                name => format!("{hint} (Chosen: {name})").into(),
            },
            _ => hint.into(),
        })
        .collect();
    // A resolved effect's are those it was made with (CR 611.2c).
    let words: Vec<Words> = offered
        .iter()
        .map(|entry| match entry {
            CopyEntry::Next(effect, ..) => effect.words,
            _ => cantrip_api::Query::words(&*cx, of(entry).0),
        })
        .collect();
    let hint_words: Vec<Option<(CardId, Words)>> = if words.iter().any(|w| !w.is_printed()) {
        texts.iter().zip(&words).map(|(&(_, card, _), &w)| (!w.is_printed()).then_some((card, w))).collect()
    } else {
        Vec::new()
    };
    let ask = RequestKind::ChooseReplacement {
        subject: Some(entering.object),
        life: None,
        sources: texts.iter().map(|&(id, _, _)| id).collect(),
        hints,
        hint_words,
        damage: None,
        turn: false, part: None,
        counters: Vec::new(),
        draw: false,
        mana: false,
    };
    let player = entering.controller;
    let publishes = cx.publishes_choices().then(|| crate::Publishes {
        source: entering.object,
        to: ChosenTo::ApplyFirst,
        shape: crate::Shape::Effects(
            texts.iter().zip(&words).map(|(&(of, card, hint), w)| Some((ChoiceMade::Effect { of, hint, card, words: w.key() }, None))).collect(),
        ),
    });
    let chosen = match cx.ask_publishing(player, ask, publishes)? {
        Answer::Index(i) => offered.get(i as usize).copied(),
        _ => None,
    };
    Ok(chosen.or(offered.first().copied()))
}

/// Applies `replacement`, one of the text `entering` would have now, read in the words it would have there (CR 612.1, 614.12,
/// `words_for_entry`): those of what it already enters as a copy of, and the text changes it carries as a permanent spell alone (CR
/// 400.7a), in the order they apply to that text. A Clone with "Elf -> Goblin" and then "Wall -> Elf" that enters as a copy of Primal
/// Clay becomes a 1/6 Goblin, though on the Clone's own text neither change waits for the other (CR 613.8). Nothing until a text
/// has been changed.
fn in_entry_text(cx: &mut Cx, entering: &mut Entering, replacement: Enters) -> R<()> {
    if !cx.s().text_changed {
        return Ok(replacement(cx, entering)?);
    }
    let words = cantrip_api::words_for_entry(cx.cards(), cx.s(), entering);
    Ok(cx.as_ability(entering.object, words, |cx| replacement(cx, entering))?)
}

/// The lasting "the next time ... enter as copies" effects that applied to `object`'s entry (`Game::next_copies`) are used up as it
/// arrives (CR 611.2c, 614.5): all that enter with it have been worked out by then, before any of them arrived. The entry is the
/// event that settles the game after them. An arrival only judged (`Arrival::Judged`) uses up nothing: the note has to last until its
/// entry is worked out.
fn next_copies_used(cx: &mut Cx, object: ObjectId) {
    if cx.g.next_copies.is_empty() {
        return;
    }
    let (used, left): (Vec<_>, Vec<_>) = std::mem::take(&mut cx.g.next_copies).into_iter().partition(|&(id, _)| id == object);
    cx.g.next_copies = left;
    if !used.is_empty() {
        cx.st().effects_retain(|e| !matches!(e.kind, EffectKind::NextEnterAsCopies { .. }) || !used.iter().any(|&(_, t)| t == e.timestamp));
    }
}

/// Applies a copy replacement to the entry (CR 616.1c, `CardDef::enters_as_copy`), noting the counters it gives it
/// (`Entering::copy_counters`), and says whether it was a copy effect that made it a copy (`Entering::enter_as_copy_of`). One that
/// was takes the place of what an earlier one does besides giving copiable values (CR 707.9e, 707.9g); one that was not -
/// declined, or no copy effect (Primal Clay's own "it becomes your choice of ...") - leaves that to happen.
fn apply_entering_as_copy(cx: &mut Cx, entering: &mut Entering, enters_as_copy: Enters) -> R<bool> {
    let text = entering_text(cx, entering);
    let counters = entering.counters;
    let earlier = entering.copied.take();
    in_entry_text(cx, entering, enters_as_copy)?;
    for ((copys, now), before) in entering.copy_counters.iter_mut().zip(entering.counters).zip(counters) {
        *copys += now - before;
    }
    if entering.copied.is_some() {
        // Its exceptions are this copy's from here on.
        entering.exceptions_applied = false;
        return Ok(true);
    }
    entering.copied = earlier;
    // A copy the engine isn't told of would leave an earlier one's additional effects standing.
    if layers::verifying() && entering_text(cx, entering) != text {
        panic!("{}'s `CardDef::enters_as_copy` made it a copy without `Entering::enter_as_copy_of`", cx.cards().get(text).name);
    }
    Ok(false)
}

/// The additional counters the copy effect it enters by gives it (`CopyAlso::counters`, Spark Double's "except it enters with an
/// additional +1/+1 counter on it if it's a creature"), of the last one applied alone: an earlier one's don't happen (CR
/// 707.9e). Judged on it as it would exist as that copy (CR 707.9f, 614.12), by the words its own text, which says so, has (CR 612.2).
fn copy_effects_counters(cx: &mut Cx, entering: &mut Entering) {
    let Some(counters) = entering.copied.and_then(|copied| copied.also.counters) else { return };
    let words = cx.words(entering.object);
    let counts = counters.counters(&as_it_would_exist(cx, entering).chars, words);
    add_counters(entering, &counts);
    for (copys, count) in entering.copy_counters.iter_mut().zip(counts) {
        *copys += count;
    }
}

/// Read ahead (CR 702.155b, 715.3b): "As this Saga enters, choose a number between one and this Saga's final chapter
/// number" and "This Saga enters with the chosen number of lore counters on it" - replacement effects (CR 614.1c) whose
/// choice is made before it enters (CR 614.12a), by the player it enters under. Only a Saga that would have read ahead on
/// the battlefield chooses (CR 614.12): by its own text or a copy's, or given by a static ability that would apply to it
/// there (Barbara Wright's "Sagas you control have read ahead"), and not one that would have lost its abilities there. Its
/// final chapter number is that of the chapter abilities it would have (CR 715.2d); one with none has no number to choose.
/// The number chosen is the lore counters it enters with (`counters::intrinsic`), in place of a Saga's one (CR 715.3a).
/// `may_lose`: a static ability could take its abilities there (`prepare_entry`); a resolved effect that changed it as a
/// permanent spell (CR 400.7a) is looked for here, once it has chapters.
fn choose_read_ahead(cx: &mut Cx, entering: &mut Entering, may_lose: bool) -> R<()> {
    // Its chapter abilities are its text's - its face's, or the copy's it enters as (no printed card gives a permanent a
    // chapter ability): with none it has no final chapter, and nothing to choose.
    let def = cx.cards().get(entering_card(cx, entering));
    if final_chapter(def.abilities.iter()) == 0 {
        return Ok(());
    }
    // Where no static ability or effect on the spell could give it abilities or take them (or make it a Saga or not one),
    // and no copy effect or "it's a ..." could make it other than its card, it is on the battlefield what its card says.
    let judged = may_lose
        || entering.copy.is_some()
        || entering.becomes.is_some()
        || layers::ability_grants_present(cx.cards(), cx.s())
        || spell_changed(cx, entering, |_| true);
    let last = if judged {
        let would = as_it_would_exist(cx, entering);
        if would.lost || !would.chars.has(Keyword::ReadAhead) || !would.chars.has_subtype(Subtype::Saga) {
            return Ok(());
        }
        final_chapter(would.chars.abilities().map(|a| cx.cards().ability(a)))
    } else {
        if !def.keywords.has(Keyword::ReadAhead) || !def.subtypes.has(Subtype::Saga) {
            return Ok(());
        }
        final_chapter(def.abilities.iter())
    };
    if last == 0 {
        return Ok(());
    }
    let ask = RequestKind::ChooseNumber {
        source: entering.object,
        least: 1,
        most: u32::from(last),
        heading: "Read ahead: choose the chapter it starts on (it enters with that many lore counters)",
    };
    // The core checks the answer is one offered (`validate`).
    entering.read_ahead = match cx.ask_told(entering.controller, ask)? {
        Answer::Announce(n) => u8::try_from(n).ok(),
        _ => None,
    };
    Ok(())
}

/// Whether riot could apply to the permanent `entering` would be (CR 702.136a, 614.12), now or once the other replacements
/// that modify how it enters have applied (CR 616.1f): its text prints riot (its face's, or the copy's it enters as), an
/// "it's a ..." could give it some, or a layer 6 static ability could grant it - one already on the battlefield
/// (Spider-Punk's "Other Spiders you control have riot" to a Roaming Throne whose choice makes it a Spider), or one of its
/// own text that would apply to it once it's there, characteristic-defining or not (CR 614.12: "continuous effects from the
/// permanent's own static abilities": Rhythm of the Wild's "Nontoken creatures you control have riot" to itself, entering
/// as a creature under Opalescence) - or a resolved effect gave it some as a permanent spell, which the permanent it becomes
/// keeps (CR 400.7a: Domri, Chaos Bringer's "If that mana is spent on a creature spell, it gains riot"). The guard that keeps
/// an entry with no riot free of the judging.
fn riot_may_apply(cx: &Cx, entering: &Entering) -> bool {
    let def = cx.cards().get(entering_card(cx, entering));
    entering_texts(cx, entering).any(|(text, _)| cx.cards().get(text).riot)
        || entering.becomes.is_some()
        || def.statics.iter().any(|s| s.layer == Layer::Ability)
        || layers::ability_grants_present(cx.cards(), cx.s())
        || spell_changed(cx, entering, |k| layers::effect_layer(k) == Some(Layer::Ability))
}

/// How many instances of riot the permanent `entering` would have on the battlefield (CR 702.136b, 614.12, `Chars::riot`), as
/// the replacements applied so far have made it: printed, by the text of a copy it enters as, or given by a static ability
/// that would apply to it there, or by an effect it had as a permanent spell (CR 400.7a) - none it would have lost there
/// (CR 613.1f, 305.7).
fn riot_instances(cx: &mut Cx, entering: &Entering) -> u16 {
    let def = cx.cards().get(entering_card(cx, entering));
    // Where no static ability or effect on the spell could give it abilities or take them, and no copy effect or "it's a
    // ..." could make it other than its card, it has the riot its card prints.
    let judged = entering.copy.is_some()
        || entering.becomes.is_some()
        || def.statics.iter().any(|s| s.layer == Layer::Ability || s.loses_all || s.sets_land_subtypes)
        || layers::abilities_may_be_lost(cx.cards(), cx.s())
        || layers::ability_grants_present(cx.cards(), cx.s())
        || spell_changed(cx, entering, |_| true);
    if !judged {
        return u16::from(def.riot);
    }
    let would = as_it_would_exist(cx, entering);
    if would.lost { 0 } else { would.chars.riot }
}

/// Whether an "enters with ... counters" ability (`AbilityDef::EntersWith`: bloodthirst) could apply to the permanent `entering`
/// would be (CR 614.12), now or once the other replacements that modify how it enters have applied (CR 616.1f): its text prints
/// one (its face's, or the copy's it enters as), or a copy effect's exception, an "it's a ...", a static ability or an effect it had
/// as a permanent spell (CR 400.7a) could give it one. The guard that keeps every other entry free of the judging.
fn enters_with_may_apply(cx: &Cx, entering: &Entering) -> bool {
    let is_one = |a: &AbilityDef| matches!(a, AbilityDef::EntersWith(_));
    let prints = |def: &CardDef| def.abilities.iter().any(is_one) || def.delayed.iter().any(is_one);
    entering_texts(cx, entering).any(|(text, _)| prints(cx.cards().get(text)))
        || entering.copy.is_some_and(|c| c.extra_instances().any(|a| is_one(cx.cards().ability(a))))
        || entering.becomes.is_some_and(|b| cx.cards().get(b.card).delayed.iter().any(is_one))
        || layers::enters_with_given_possible(cx.cards(), cx.s())
}

/// The next "enters with ... counters" ability to apply to `entering`, which would exist as `would` (CR 614.12, 616.1f), of those that
/// `applied` says have not: which instance of which ability (CR 702.54c: "each applies separately"), and how many of which
/// counters it gives. One that gives none - bloodthirst, no opponent having been dealt damage this turn - does not apply.
pub(crate) fn enters_with(cx: &Cx, would: &Chars, entering: &Entering, applied: impl Fn(AbilityRef, u8) -> bool) -> Vec<(AbilityRef, u8, CounterKind, u32)> {
    let mut found = Vec::new();
    for (nth, ability) in would.abilities().enumerate() {
        let AbilityDef::EntersWith(def) = cx.cards().ability(ability) else { continue };
        let instance = would.instance(nth);
        if !applied(ability, instance) {
            let count = (def.count)(cx, entering);
            if count > 0 {
                found.push((ability, instance, (def.counter)(cx, entering), count));
            }
        }
    }
    found
}

/// `count` more `counter`s for `entering` to enter with, which one `enters_with` ability gives it (CR 122.6).
pub(crate) fn apply_enters_with(entering: &mut Entering, counter: CounterKind, count: u32) {
    entering.counters[counter as usize] += count as i32;
}

/// One instance of riot applied to `entering` (CR 702.136a): "You may have this permanent enter with an additional +1/+1
/// counter on it. If you don't, it gains haste" - a replacement effect (CR 614.1c) whose choice is made as it applies, before
/// it enters (CR 614.12a), by the player it enters under. Each instance is a replacement of its own, chosen separately
/// (CR 702.136b), and ordered with the other replacements that modify how it enters, its own "as this enters" among them
/// (CR 616.1, `replace::entry`): one that makes it get riot (Roaming Throne naming Spider under Spider-Punk) has riot apply
/// after it, and riot may apply before one that would take it away (Rhythm of the Wild's ruling, of Rescuer Sphinx). A
/// counter chosen is one more it enters with (`Entering::counters`); one that can't be put on it (Solemnity) is haste
/// instead (the riot cards' ruling), and haste chosen it gains as it enters (`Entering::keywords`). A
/// question with no answer yet leaves the entry as if the counter were chosen; the run is replayed with the answer
/// (`Cx::ask_core`).
pub(crate) fn apply_riot(cx: &mut Cx, entering: &mut Entering) {
    let rules = cx.cards().intrinsic;
    let modes = vec![Label::Option(rules, intrinsic::RIOT_COUNTER), Label::Option(rules, intrinsic::RIOT_HASTE)];
    let ask = RequestKind::ChooseModes {
        source: entering.object,
        modes,
        eligible: vec![intrinsic::RIOT_COUNTER, intrinsic::RIOT_HASTE],
        count: 1,
        at_most: 0,
        affordable: Vec::new(),
        additional_cost: false,
        repeat: false,
        pawprints: Vec::new(),
    };
    // The core checks the answer is one offered (`validate`).
    let chosen = match cx.ask_told(entering.controller, ask) {
        Ok(Answer::Modes(m)) => m.first().copied().unwrap_or(intrinsic::RIOT_COUNTER),
        _ => intrinsic::RIOT_COUNTER,
    };
    if chosen == intrinsic::RIOT_COUNTER
        && !crate::static_rules::counters_banned(&*cx, cx.cards(), entering.object, entering.controller, CounterKind::PlusOne)
    {
        entering.counters[CounterKind::PlusOne as usize] += 1;
    } else {
        entering.keywords = entering.keywords.with(Keyword::Haste);
    }
}

/// "It enters with ... and with trample" (CR 614.1c), or riot's "if you don't, it gains haste" (CR 702.136a): the permanent `id`, as
/// it arrives, has `keywords` from then on, for as long as it is that object (CR 611.2a, 400.7) - an effect of the replacement
/// that applied, which its text changing by a copy effect (Kavu Titan's ruling), riot granted by a permanent that has left since
/// (Rhythm of the Wild's ruling) or riot lost later does not end. Its timestamp is its arrival's, so "loses all abilities" later
/// takes it (CR 613.7).
///
/// For `Entering::haste_this_turn` ("it gains haste until end of turn") the same with that `duration`.
fn enter_with_keywords(cx: &mut Cx, id: ObjectId, keywords: Keywords, duration: Duration) {
    enter_with(cx, id, [EffectKind::AddKeywords(keywords)], duration);
}

/// "Enters ... as a Mutant in addition to its other types" (CR 614.1c, 205.1b; `Entering::subtypes`): what a replacement effect of another
/// permanent says it is, it is as it arrives and for as long as it is that object, whatever becomes of that permanent, as
/// `enter_with_keywords` for a keyword. An effect in layer 4 (CR 613.1d), no copiable value (CR 707.2): becoming a copy later leaves
/// it, and what copies it doesn't have it.
fn enter_with_subtypes(cx: &mut Cx, id: ObjectId, subtypes: SubtypeSet) {
    enter_with(cx, id, subtypes.iter().map(EffectKind::AddSubtype), Duration::Indefinite);
}

/// "As [it] enters, it becomes a 7/7 Dinosaur creature in addition to its other types" (CR 614.1c, `ReplacementDef::enters_as`): the
/// types (layer 4) and the base power and toughness (layer 7b) it has from its arrival, for as long as it is that object (CR 611.2a).
fn enter_as_also(cx: &mut Cx, id: ObjectId, also: AlsoBecomes) {
    let types = (also.types != TypeSet::NONE).then_some(EffectKind::AddTypes(also.types));
    let base = also.power_toughness.map(|(power, toughness)| EffectKind::SetPt(power, toughness));
    enter_with(cx, id, types.into_iter().chain(also.subtypes.iter().map(EffectKind::AddSubtype)).chain(base), Duration::Indefinite);
}

/// The continuous effects `kinds` on the permanent `id` as it arrives, at one timestamp.
fn enter_with(cx: &mut Cx, id: ObjectId, kinds: impl IntoIterator<Item = EffectKind>, duration: Duration) {
    let timestamp = cx.st().timestamp();
    let controller = cx.s().obj(id).controller;
    for kind in kinds {
        cx.st().effect_push(cantrip_state::ContinuousEffect { source: id, controller, timestamp, affected: id, kind, duration, words: Words::NONE });
    }
}

/// "Become a copy of [...] until ..." as the permanent `id` enters (CR 614.1c, 707.5; `CopyAlso::lasts`): it is the copy as it arrives,
/// and what it is without it once that ends, as with `become_copy`. One such copy beneath it is an effect of its own, ending when it does.
pub(crate) fn entered_as_ending_copy(cx: &mut Cx, id: ObjectId, made: CopyMade) {
    let CopiesBeneath { always, ending } = made.beneath;
    let mut prior = always;
    if let Some((copy, lasts)) = ending {
        entered_under_copy(cx, id, prior, lasts);
        prior = Some(copy);
    }
    entered_under_copy(cx, id, prior, made.also.lasts);
}

/// The copy effect on the entered permanent `id` over the values `prior`; none for a copy that doesn't end, which is what it is.
fn entered_under_copy(cx: &mut Cx, id: ObjectId, prior: Option<Copiable>, lasts: CopyLasts) {
    let duration = match lasts {
        CopyLasts::Always => return,
        CopyLasts::EndOfTurn => Duration::EndOfTurn,
        CopyLasts::UntilTurnedFaceDown => Duration::UntilTurnedFaceDown,
    };
    let timestamp = cx.st().timestamp();
    let controller = cx.s().obj(id).controller;
    let kind = EffectKind::RestoreCopy { prior, entered: true };
    cx.st().effect_push(cantrip_state::ContinuousEffect { source: id, controller, timestamp, affected: id, kind, duration, words: Words::NONE });
}

/// Notes `card`'s `CardDef::enters` as the entering permanent's own replacements still to apply (`Entering::own`): its
/// face's, or those of what it enters as a copy of (CR 707.9a) - `prepare_entry` notes the one text it enters with.
fn own_to_apply(entering: &mut Entering, card: CardId) {
    debug_assert!(entering.own.is_none(), "a permanent enters with the own replacements of one text");
    entering.own = Some(card);
}

/// The texts with a `CardDef::enters` that the exceptions of the copy it enters as add (`Copiable::with_text`, CR 707.9a), every
/// instance (CR 113.2c), those of a merged permanent's other components too (CR 702.140e); none of one entering face down, whose
/// copy being face down hides (CR 708.2, 708.10). They stay with the copy whatever becomes of its text box (`Copiable::rules_text`).
/// None once they have applied (`Entering::exceptions_applied`).
fn exception_enters<'a>(cx: &'a Cx, entering: &'a Entering) -> impl Iterator<Item = CardId> + 'a {
    let copy = entering.copy.as_ref().filter(|_| !entering.exceptions_applied && turned_face_down(cx, cx.s().obj(entering.object)).is_none());
    copy.into_iter()
        .flat_map(|c| cx.s().merged_sources(c).iter().chain(std::iter::once(c)))
        .flat_map(Copiable::extra_texts)
        .filter(|&text| cx.cards().get(text).enters.is_some())
}

/// The texts of `entering`'s text, each with the component it is of where that is another than the topmost: the one it is named by
/// (`entering_text`), then those of a text box it got (`CardTable::box_texts`), or of the merged permanent it enters as a copy of (CR
/// 702.140e, 707.2: a Clone copying Gemrazer over Triskelion has Triskelion's "enters with" as well).
pub(crate) fn entering_texts<'a>(cx: &'a Cx, entering: &'a Entering) -> impl Iterator<Item = (CardId, Option<CardId>)> + 'a {
    let held = cx.s().text_box(entering.text);
    let own = if held.is_none() { Some((entering_card(cx, entering), None)) } else { None };
    let merged = entering.copy.as_ref().filter(|c| held.is_none() && c.merged != 0 && turned_face_down(cx, cx.s().obj(entering.object)).is_none());
    own.into_iter()
        .chain(held.into_iter().flat_map(|(values, others)| CardTable::box_texts(values, others).map(|(text, component, _)| (text, component))))
        .chain(merged.into_iter().flat_map(|c| cx.s().merged_sources(c)).map(|v| (cx.cards().half_up(v.card, entering.flipped), Some(v.card))))
}

/// Those of `entering_texts` with a `CardDef::enters`.
fn text_enters<'a>(cx: &'a Cx, entering: &'a Entering) -> impl Iterator<Item = CardId> + 'a {
    entering_texts(cx, entering).map(|(text, _)| text).filter(|&text| cx.cards().get(text).enters.is_some())
}

/// The one of its texts that chose, sacrificed or made what the entry says as it entered (CR 607.2d): the one with the "as this
/// enters", and with none the text it is named by, whose copy replacement did (Primal Clay's).
fn entry_maker(cx: &Cx, entering: &Entering) -> CardId {
    text_enters(cx, entering).next().unwrap_or_else(|| entering_text(cx, entering))
}

/// Whether an own replacement of `entering` still to apply may exchange its text box (`CardDef::enters_exchanging_text`).
pub(crate) fn may_exchange_text(cx: &Cx, entering: &Entering) -> bool {
    entering.own.is_some_and(|own| own != cx.cards().intrinsic) && text_enters(cx, entering).any(|text| cx.cards().get(text).enters_exchanging_text)
}

/// The text of a copy's exceptions whose replacement may be applied before one that would exchange the text box (CR 616.1e): Flesh
/// Duplicate's "has vanishing 3", as a copy of Deadpool, Trading Card. Exchanged first, it may become a copy of something else and have
/// no vanishing. With no exchange to come they are applied with its text's (`apply_own_entering`).
pub(crate) fn exceptions_before_exchange(cx: &Cx, entering: &Entering) -> Option<CardId> {
    if may_exchange_text(cx, entering) { exception_enters(cx, entering).next() } else { None }
}

/// The definition whose rules text `entering` would have as it enters: `entering_card`'s, or that of the text box it got (CR 612.5).
pub(crate) fn entering_text(cx: &Cx, entering: &Entering) -> CardId {
    cx.s().text_box(entering.text).map_or_else(|| entering_card(cx, entering), |(values, _)| values.card)
}

/// "As [this] enters, you may exchange [its] text box and another creature's" (CR 612.5, 701.12h, 614.12a), `other` chosen: the
/// permanent enters with the text box `other` has now, and `other` gets the one the permanent would have, each as it is at the choice
/// - an exchange chosen for another permanent entering with it counts, though neither has happened yet. Both happen as it arrives
/// (`texts_exchanged`), so not at all if it goes elsewhere instead.
pub(crate) fn exchange_text_as_enters(cx: &mut Cx, entering: &mut Entering, other: ObjectId) {
    // One it got a moment ago goes on under the name it has (`exchanged_text_enters` asks which it had).
    let its = if entering.text != 0 {
        entering.text
    } else {
        let (values, others) = cantrip_api::text_box_entering(cx.cards(), cx.s(), entering, entering_card(cx, entering));
        cx.st().text_box_push(values, &others)
    };
    let pending = cx.g.next_texts.iter().rev().find(|&&(_, of, _)| of == other).map(|&(_, _, text)| text);
    entering.text = match pending {
        Some(text) => text,
        None => {
            let (values, others) = cantrip_api::text_box_of(cx.cards(), cx.s(), other);
            cx.st().text_box_push(values, &others)
        }
    };
    cx.g.next_texts.push((entering.object, other, its));
}

/// Exchanges the text boxes chosen as `object` entered, now that it is the permanent `id` (`exchange_text_as_enters`): `text` is the
/// one it has, and each creature chosen gets the one it gave last. Neither effect has a stated duration, and each lasts for as
/// long as its permanent is that object, whatever becomes of the other (CR 611.2a, 400.7).
fn texts_exchanged(cx: &mut Cx, object: ObjectId, id: ObjectId, text: u32, judged: bool) {
    if text == 0 {
        return;
    }
    let given: Vec<(ObjectId, u32)> = cx.g.next_texts.iter().filter(|&&(of, _, _)| of == object).map(|&(_, other, text)| (other, text)).collect();
    if !judged {
        cx.g.next_texts.retain(|&(of, _, _)| of != object);
    }
    let controller = cx.s().obj(id).controller;
    let timestamp = cx.st().timestamp();
    let mut hold = |affected: ObjectId, text: u32, entered: bool| {
        let kind = EffectKind::HoldText { text, entered };
        cx.st().effect_push(cantrip_state::ContinuousEffect { source: id, controller, timestamp, affected, kind, duration: Duration::Indefinite, words: Words::NONE });
        note_statics(cx, affected);
    };
    hold(id, text, true);
    for (i, &(other, text)) in given.iter().enumerate() {
        if given[i + 1..].iter().all(|&(later, _)| later != other) {
            hold(other, text, false);
        }
    }
}

/// "Exchange the text boxes of those creatures" as a spell or ability of `source` resolves, for `duration` (CR 612.5, 701.12h): each has
/// the rules text the other one had, both read before either changes. All or nothing (CR 701.12a): with one of them not on the
/// battlefield none of it happens, nor if the duration is over before it begins (CR 611.2b). Each half then goes on whatever becomes of
/// the other permanent, and neither follows what changes the other's text later. Whether it happened.
pub(crate) fn exchange_text_boxes(cx: &mut Cx, source: ObjectId, a: ObjectId, b: ObjectId, duration: Duration) -> bool {
    let there = |id: ObjectId| live(cx.s(), id) && cx.s().obj(id).zone.is(ZoneKind::Battlefield);
    if !there(a) || !there(b) || (duration == Duration::WhileSourceOnBattlefield && !there(source)) {
        return false;
    }
    let boxes = [a, b].map(|id| cantrip_api::text_box_of(cx.cards(), cx.s(), id));
    let [of_a, of_b] = boxes.map(|(values, others)| cx.st().text_box_push(values, &others));
    cx.instruction(
        |cx| {
            for (affected, text) in [(a, of_b), (b, of_a)] {
                cx.begin_effect(source, affected, EffectKind::HoldText { text, entered: false }, duration);
                note_statics(cx, affected);
            }
        },
        |_| true,
    );
    true
}

/// What the text box it got adds to the replacements of its entry (CR 616.1f: the process is repeated for those that have become
/// applicable), those of an earlier tier first: under whose control it enters (CR 616.1b), as a copy of what (616.1c), with its back
/// face up (616.1d). Its other "enters" replacements are to be ordered with the rest, as the first text's were (`Entering::own`). A text
/// box it had before, exchanged back, has had its one opportunity to affect the entry (CR 614.5): only exceptions of a copy are left.
fn exchanged_text_enters(cx: &mut Cx, entering: &mut Entering) -> R<()> {
    let (object, got) = (entering.object, entering.text);
    if cx.g.next_texts.iter().any(|&(of, _, text)| of == object && text == got) {
        if exception_enters(cx, entering).next().is_some() {
            own_to_apply(entering, cx.cards().intrinsic);
        }
        return Ok(());
    }
    its_text_enters_under(cx, entering, true)?;
    let own = entering_texts(cx, entering).find_map(|(text, _)| cx.cards().get(text).enters_as_copy);
    if let Some(enters_as_copy) = own
        && !lost_as_it_enters(cx, entering, true)
    {
        let before = entering.copy.filter(|_| copy_over(cx, entering));
        if apply_entering_as_copy(cx, entering, enters_as_copy)? {
            if let Some(before) = before {
                let face = cx.cards().face(cx.s().obj(entering.object).card, entering.transformed);
                entering_keeps_colors(cx, entering, before, face);
            }
            copy_effects_counters(cx, entering);
        }
    }
    if !entering.transformed && enters_by_daybound(cx, entering, true) {
        entering.transformed = true;
    }
    let text = entering_text(cx, entering);
    if text_enters(cx, entering).next().is_some() || exception_enters(cx, entering).next().is_some() {
        own_to_apply(entering, text);
    }
    Ok(())
}

/// Applies the entering permanent's own replacement (`Entering::own`, CR 614.1c-d): its card's `CardDef::enters`, to the
/// entry as the replacements applied so far have left it - under `controller`, tapped or not. Applied once: it is
/// emptied once it has applied, and names the text applying while it does (`Query::enters_asker`). The texts the exceptions of the
/// copy it enters as add (`Copiable::with_text`) apply theirs with it, after it, each instance once (CR 707.9a, 113.2c): Flesh
/// Duplicate's "has vanishing 3". They are one replacement here, so no other is ordered between them, and what an exception's text
/// chose is not kept as a choice of the permanent's (`keep_chosen` reads the one text it enters with): none has one. Where its text
/// may exchange its text box they are a replacement of their own, which may be applied first (`exceptions_before_exchange`, applied
/// with `exceptions` alone). One that asks a question with no answer yet leaves the entry as far as it got; the run goes on and is
/// replayed with the answer (`Cx::ask_core`), as for every question a zone change asks.
///
/// A text that exchanges its text box as it enters (`CardDef::enters_exchanging_text`) leaves the permanent with another text, whose own
/// replacements are the ones to apply next, with those of the copy's exceptions, which are not of the text box
/// (`exchanged_text_enters`).
pub(crate) fn apply_own_entering(cx: &mut Cx, entering: &mut Entering, controller: PlayerId, tapped: bool, exceptions: bool) {
    let Some(card) = entering.own else { return };
    entering.controller = controller;
    entering.tapped = tapped;
    let own = Some(()).filter(|_| !exceptions && card != cx.cards().intrinsic);
    let texts: Vec<CardId> = own.into_iter().flat_map(|_| text_enters(cx, entering)).chain(exception_enters(cx, entering)).collect();
    for text in texts {
        let Some(enters) = cx.cards().get(text).enters else { continue };
        entering.own = Some(text);
        let before = *entering;
        let _ = cx.own_text(false, |cx| in_entry_text(cx, entering, enters));
        if layers::verifying()
            && let Some(fault) = enters_tier_fault(&before, entering)
        {
            panic!("{}'s `CardDef::enters` {fault}", cx.cards().get(text).name);
        }
        if entering.text != before.text {
            debug_assert!(cx.cards().get(text).enters_exchanging_text, "{} exchanges its text box as it enters", cx.cards().get(text).name);
            entering.own = None;
            let _ = cx.own_text(false, |cx| exchanged_text_enters(cx, entering));
            return;
        }
    }
    entering.exceptions_applied = true;
    entering.own = Some(card).filter(|_| exceptions);
}

/// What `entering` chose as it entered (CR 614.12a), as the permanent keeps it: with the text that made the choices
/// (`Choices`, CR 607.2d, 607.2f): the text it enters with (`entry_maker`), whose own "as this enters" is the only one of
/// its own that modifies how it enters (`prepare_entry`: its face's, or what it enters as a copy of, CR 707.9a), printed or
/// of the copiable values it enters with, acquired as its own (CR 607.5).
fn keep_chosen(cx: &Cx, entering: &Entering) -> Choices {
    let made = Entered {
        color: entering.chosen_color,
        subtype: entering.chosen_subtype,
        subtype_pair: entering.chosen_subtype_pair,
        player_pair: entering.chosen_player_pair,
        colors: entering.chosen_colors,
        players_options: entering.chosen_players_options,
        player: entering.chosen_player,
        secret_player: entering.secret_player.map(|chosen| (chosen, entering.controller)),
        card: entering.chosen_card,
        option: entering.chosen_option,
        number: entering.chosen_number,
        object: entering.chosen_object,
    };
    let text = if made.any() { cx.cards().linked_card(entry_maker(cx, entering)) } else { CardId(0) };
    let mut choices = Choices::entered(text, made);
    if let Some(other) = entering.other_chosen_card {
        choices.keep(Linked { object: entering.object, text, acquired: Acquired::OWN }, Kept::another_name(other));
    }
    choices
}

/// The replacement effects that modify how a permanent enters (CR 614.12) applied to its entry `proposed`: its own
/// (`Entering::own`) and every other that applies, each once, in the order its controller chooses where more than one
/// applies (CR 616.1: "the affected object's controller ... chooses one to apply"), each judged on it as it would exist
/// with those applied before it (CR 614.12, 616.1f). Spelunking's "lands you control enter untapped" and a land's own
/// "this land enters tapped": applied in the order its controller chooses, it enters tapped or untapped (Spelunking's
/// ruling). `entering` is left as they made it, but for where it goes and whether it enters tapped and under whom, which are
/// the returned zone change's; an entry its own replacement sent elsewhere (`Entering::instead`) goes there.
///
/// Each instance of riot it would have is one of them (CR 702.136b, `apply_riot`), offered while it would have more
/// instances than have applied.
///
/// So is each "enters with ... counters" ability it would have, printed or given (`AbilityDef::EntersWith`, `enters_with`:
/// bloodthirst, CR 702.54c).
///
/// The counters it enters with because of what it is - a planeswalker's loyalty, a battle's defense, a Saga's lore counter - are
/// one of them too (CR 306.5b, 310.4b, 715.3a, `intrinsic_counters`), asked about only where their place among the others can
/// make a difference (`replace::intrinsic_order_matters`).
///
/// Where nothing could apply but one kind - its own, its riot, its "enters with" abilities, its intrinsic counters or the others -
/// there is nothing to order: they are applied as they are, and nothing is judged but riot's instances, those abilities and those
/// counters.
fn entry_replacements(cx: &mut Cx, entering: &mut Entering, proposed: ZoneChange) -> ZoneChange {
    let own = entering.own.is_some();
    let intrinsic = intrinsic_may_apply(cx, entering);
    if intrinsic && apply_intrinsic_past_copy(cx, entering) {
        // It has had its one opportunity (CR 614.5).
        cx.lineage.push((entering.object, 0, crate::replace::Origin::Intrinsic));
        let change = ordered_entry(cx, entering, proposed);
        cx.lineage.pop();
        return change;
    }
    let riot = riot_may_apply(cx, entering);
    let with = enters_with_may_apply(cx, entering);
    // A copy's own replacements that function from every zone are its, not its card's (`judged_entering`).
    let copy_replaces = copy_over(cx, entering) && entering.copy.is_some_and(|c| crate::replace::copy_replaces(cx, entering_card(cx, entering), &c));
    let others = copy_replaces || crate::replace::zone_change_possible(cx, &proposed);
    // The counters the effect putting it there gives it for what it is (`Entering::counters_if`) are judged on it as it would
    // exist as they apply, ordered with the rest (CR 614.12, 616.1): never the shortcut.
    // Nor is a text that exchanges its text box: the one it gets may bring any kind of them (CR 616.1f).
    let exchanges = may_exchange_text(cx, entering);
    if entering.counters_if.is_none() && !exchanges && [own, riot, with, intrinsic, others].into_iter().filter(|&kind| kind).count() <= 1 {
        let mut proposed = proposed;
        apply_own_entering(cx, entering, proposed.controller, proposed.tapped, false);
        proposed.controller = entering.controller;
        proposed.tapped = entering.tapped;
        // An entry its own replacement turned into a move elsewhere (CR 614.12): it does not enter at all.
        if let Some(instead) = entering.instead {
            return crate::replace::zone_change(cx, crate::replace::sent_instead(cx, proposed, instead));
        }
        // Riot alone: each instance applied in turn, judged again after the one before (CR 616.1f).
        if riot {
            let mut applied = 0;
            while riot_instances(cx, entering) > applied {
                apply_riot(cx, entering);
                applied += 1;
            }
        }
        // Its "enters with ... counters" abilities alone, in the same way.
        if with {
            let mut applied = Vec::new();
            loop {
                let would = as_it_would_exist(cx, entering).chars;
                let next = enters_with(cx, &would, entering, |a, i| applied.contains(&(a, i))).first().copied();
                let Some((ability, instance, counter, count)) = next else { break };
                apply_enters_with(entering, counter, count);
                applied.push((ability, instance));
            }
        }
        if intrinsic {
            let would = may_differ_there(cx, entering).then(|| as_it_would_exist(cx, entering).chars);
            let counts = intrinsic_counters(cx, entering, would.as_ref());
            add_counters(entering, &counts);
        }
        return judged_entering(cx, entering, false, |cx| crate::replace::zone_change_of(cx, proposed, Some(entering)));
    }
    ordered_entry(cx, entering, proposed)
}

/// `entry_replacements` where more than one effect could apply: each judged on the permanent as it would exist with the ones
/// before it, from the start, whatever its own replacements make of it (CR 614.12).
fn ordered_entry(cx: &mut Cx, entering: &mut Entering, proposed: ZoneChange) -> ZoneChange {
    let would = as_it_would_exist(cx, entering);
    let outer = cx.entering.replace(would);
    let change = crate::replace::entry(cx, proposed, entering);
    cx.entering = outer;
    change
}

/// Applies `entering`'s intrinsic counters at once where the ones the copy effect it enters by gives it
/// (`Entering::copy_counters`) would take that ability from it, and says whether it did. Those are no effect ordered with the
/// intrinsic one (CR 616.1c), but more than the counters it enters with as that copy. Spark Double as Kaito, Bane of
/// Nightmares on his controller's turn would be a creature and no planeswalker with its additional loyalty counter alone, but
/// its ruling is that it "enters with the appropriate number of loyalty counters as printed on the card plus one".
///
/// The counters the instruction putting it there gives it are part of the entry every effect is judged on (CR 614.12: "the
/// permanent as it would exist on the battlefield"), as whether it is put there tapped and under whose control are: the Kaito
/// Tawnos's Coffin returns on his controller's turn "with the noted number and kind of counters" is no planeswalker there, so he
/// has those and none of the ones a planeswalker enters with (CR 306.5b).
fn apply_intrinsic_past_copy(cx: &mut Cx, entering: &mut Entering) -> bool {
    if entering.copy_counters.iter().all(|&n| n == 0) {
        return false;
    }
    let mut without = *entering;
    for (n, copys) in without.counters.iter_mut().zip(entering.copy_counters) {
        *n -= copys;
    }
    let without = as_it_would_exist(cx, &without);
    let counts = intrinsic_counters(cx, entering, Some(&without.chars));
    let with = as_it_would_exist(cx, entering);
    if counts.iter().all(|&n| n == 0) || intrinsic_counters(cx, entering, Some(&with.chars)) == counts {
        return false;
    }
    add_counters(entering, &counts);
    true
}

/// A copy replacement that doesn't copy color (CR 707.9c, `Copiable::uncopied_color`), applied over the copy an earlier copy
/// replacement or the token's creation made it (CR 614.12, 616.1f: a Clone copying a Vesuvan Doppelganger that copies nothing,
/// Ardyn's black Demon token of a Doppelganger card): those copy effects never end, so its colors are theirs, `before`'s,
/// fixed (CR 613.2a). Over its own face alone, the layers read its own colors beneath (`GameState::copy_beneath`).
fn entering_keeps_colors(cx: &Cx, entering: &mut Entering, before: Copiable, face: CardId) {
    let Some(copy) = entering.copy.filter(Copiable::color_uncopied) else { return };
    let card = if before.is_own_faces() { face } else { before.card };
    entering.copy = Some(copy.colored(layers::token_chars(cx.cards(), card, Some(before)).colors));
}

/// A card's `enters` is ordered as one of the replacements any of which may be chosen (CR 616.1e). One that has it enter
/// under another player's control (CR 616.1b), as a copy (616.1c) or with its back face up (616.1d) is a replacement of an
/// earlier tier out of its place: its controller could choose another effect before it, which the rules don't allow. The
/// engine, not the card, decides which tier a replacement is in, so a verifying run stops on one (`apply_own_entering`): a
/// copy replacement is `CardDef::enters_as_copy`, one of control `CardDef::enters_under`, and the third needs a hook of its own
/// tier. What `enters` did out of its tier, from the entry before it to the entry after, if anything.
pub(crate) fn enters_tier_fault(before: &Entering, after: &Entering) -> Option<&'static str> {
    if after.copy != before.copy {
        Some("made it enter as a copy, or as another: a copy replacement is `CardDef::enters_as_copy`, applied before the others (CR 616.1c)")
    } else if after.controller != before.controller {
        Some("changed under whose control it enters: such a replacement is `CardDef::enters_under`, applied before the others (CR 616.1b)")
    } else if after.transformed != before.transformed {
        Some("changed the face it enters with: such a replacement is chosen before the others (CR 616.1d), and needs a hook of that tier")
    } else {
        None
    }
}

/// Whether a copy effect is over the object `entering` would be (`Entering::copy`), other than a double-faced token's own
/// faces (CR 707.8a, `Obj::own_faces`).
fn copy_over(cx: &Cx, entering: &Entering) -> bool {
    entering.copy.is_some_and(|c| !cx.s().obj(entering.object).own_faces(&c))
}

/// The definition `entering` would have as it enters: its face-down values where it was turned face down before it enters (CR
/// 708.3), the card a copy effect over it copies, else the face it enters with (a double-faced token's own copy values are
/// its faces', CR 707.8a) - and of a flip card's, the flipped half where it enters flipped (CR 710.2, `CardTable::half_up`).
pub(crate) fn entering_card(cx: &Cx, entering: &Entering) -> CardId {
    let obj = cx.s().obj(entering.object);
    let card = match (turned_face_down(cx, obj), entering.copy) {
        (Some(values), _) => values,
        (None, Some(c)) if !obj.own_faces(&c) => c.card,
        _ => cx.cards().face(obj.card, entering.transformed),
    };
    cx.cards().half_up(card, entering.flipped)
}

/// `cantrip_api::turned_face_down`.
pub(crate) fn turned_face_down(cx: &Cx, obj: &Obj) -> Option<CardId> {
    cantrip_api::turned_face_down(cx.cards(), obj)
}

/// What a permanent spell hands on to the permanent it becomes as it resolves (CR 400.7d, 608.3): what was chosen and paid as
/// it was cast, which the permanent's abilities can ask, the half of a Room it was cast as (CR 709.5d), and that it is bestowed
/// (CR 702.103b: "until the spell or the permanent it becomes ceases to be bestowed"). A copy of a spell has
/// what was chosen and paid for the original (CR 707.10; the Gatekeeper of Malakir ruling: "the token the copy of that spell
/// becomes ... is also kicked") but the mana, which nobody spent on it, and a copy that was cast (CR 707.12) its own. The
/// effects on the spell go on to the permanent too (`carry_effects`, CR 400.7a).
///
/// Read off the spell in one place (`of`) and given in one (`give`), each naming every field.
#[derive(Clone, Copy)]
pub(crate) struct HandedOn {
    pub kicked: u32,
    pub paid: u32,
    pub gift: Option<PlayerId>,
    pub spent: ManaPool,
    pub cast_way: u8,
    pub x: u32,
    /// The door it enters with unlocked (`spell_door`).
    pub door: u8,
    pub bestowed: bool,
}

impl HandedOn {
    pub(crate) fn of(cards: &CardTable, spell: &Obj) -> HandedOn {
        HandedOn {
            kicked: spell.kicked,
            paid: spell.paid,
            gift: spell.gift,
            spent: spell.spent,
            cast_way: spell.cast_way,
            x: spell.x,
            door: spell_door(cards, spell),
            bestowed: spell.bestowed,
        }
    }

    fn give(self, permanent: &mut Obj) {
        let HandedOn { kicked, paid, gift, spent, cast_way, x, door, bestowed } = self;
        permanent.kicked = kicked;
        permanent.paid = paid;
        permanent.gift = gift;
        permanent.spent = spent;
        permanent.cast_way = cast_way;
        permanent.x = x;
        permanent.marks.doors = door;
        permanent.bestowed = bestowed;
    }
}

/// The timestamps of objects that receive theirs at once (CR 613.7m), before any effect made as they arrive has one: for each its
/// rank (`timestamp_order`) and how many it needs, the first it gets.
fn timestamps(cx: &mut Cx, wanted: &[(usize, usize)]) -> Vec<u32> {
    let mut places: Vec<usize> = (0..wanted.len()).collect();
    places.sort_by_key(|&i| wanted[i].0);
    let mut stamps = vec![0; wanted.len()];
    for i in places {
        stamps[i] = cx.st().timestamp();
        for _ in 1..wanted[i].1 {
            cx.st().timestamp();
        }
    }
    stamps
}

/// How a permanent comes to be on the battlefield (`arrive`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arrival {
    /// For the moment of a question (`as_it_would_exist`), in the row of the object it still is.
    Judged,
    /// A token, in the row it was made with before its entry was worked out (`token_entries`).
    Made,
    /// A card from another zone, as a new object (CR 400.7).
    Moved,
}

/// The permanent `entering` describes, put on the battlefield: the one place that says what a permanent is as it enters,
/// for a card, a token, the token a copy of a spell becomes, and one judged beforehand (CR 614.12). `entering` is taken apart
/// naming every field, so that a fact added to it can't be left out of any of them. The permanent, and in `told` what is told
/// of it after its zone change. `stamp` is its timestamp (CR 613.7d), given with those of what enters with it (`timestamps`).
fn arrive(cx: &mut Cx, entering: &Entering, arrival: Arrival, stamp: u32, told: &mut Vec<Event>) -> ObjectId {
    let &Entering {
        object,
        controller,
        tapped,
        counters,
        counters_by_another,
        counters_remain,
        copy,
        prepared,
        attach,
        attach_player,
        transformed,
        flipped,
        protector,
        keywords,
        subtypes,
        haste_this_turn,
        becomes,
        also_becomes,
        melded,
        // `keep_chosen`'s.
        chosen_color: _,
        chosen_subtype: _,
        chosen_subtype_pair: _,
        chosen_player_pair: _,
        chosen_colors: _,
        chosen_players_options: _,
        chosen_player: _,
        secret_player: _,
        chosen_card: _,
        other_chosen_card: _,
        chosen_option: _,
        chosen_number: _,
        chosen_object: _,
        // What happens as it arrives, which nothing that only judges it does (`emblem_as_it_arrives`, `day_night::as_it_arrives`,
        // `copy_effects_trigger`), but for the end of a copy that ends (`entered_as_ending_copy`).
        emblem: _,
        becomes_day: _,
        copied: _,
        attached_is_copy,
        // What "enters with X counters" read, and the X a spell's permanent keeps.
        x,
        // Parts of its entry that have had their effect by now, on `counters` or on where it goes, or are still to have it.
        copy_counters: _,
        read_ahead: _,
        counters_if: _,
        own: _,
        instead: _,
        exceptions_applied: _,
        text,
    } = entering;
    #[cfg(test)]
    one_arrival_tests::judge_beforehand(cx, entering, arrival);
    if arrival != Arrival::Judged {
        next_copies_used(cx, object);
    }
    let was = cx.s().obj(object).clone();
    let spell = cantrip_api::enters_as_spell(cx.s(), object);
    let mut new = Obj::new(was.card, was.owner, Zone::BATTLEFIELD);
    new.token = was.token;
    new.token_faces = was.token_faces;
    new.card_copy = was.card_copy;
    new.commander = was.commander;
    new.commander_id = was.commander_id;
    new.controller = controller;
    new.controlled_since = cx.s().turn.number;
    new.timestamp = stamp;
    new.tapped = tapped;
    new.copy = copy;
    new.transformed = transformed;
    new.flipped = flipped;
    new.attached_to = attach;
    new.attached_player = attach_player;
    new.marks.protector = protector;
    new.marks.choices = keep_chosen(cx, entering);
    if spell {
        // Its spell's X for its own "enters" abilities (CR 107.3m), 0 for those of what it entered as a copy of (`Entering::x`).
        HandedOn { x, ..HandedOn::of(cx.cards(), &was) }.give(&mut new);
    }
    // CR 708.3: it has the face-down values in layer 1b (CR 613.2b), over the copy effects it is turned face up with (CR 708.8).
    if let Some(values) = turned_face_down(cx, &was) {
        new.face_down = true;
        // A token's is on it already, a card's the copiable values it was given (`turned_face_down`).
        let words = was.copy.filter(|_| !was.token).map_or(Words::NONE, |c| c.words);
        new.marks.face_down_as = Some(FaceDownAs::worded(values, words));
    }
    if arrival == Arrival::Judged {
        counters::hypothetical(&mut new, &counters);
    }
    let (face_down, doors) = (new.face_down, new.marks.doors);
    let id = if arrival == Arrival::Moved {
        cx.st().push_obj(new)
    } else {
        cx.st().update_obj(object, |o| *o = new);
        object
    };
    if counters_remain {
        counters::keep(cx, &was, object, id, &counters);
    }
    // The effects of spells and abilities that changed a permanent spell on the stack go on to the permanent it becomes (CR
    // 400.7a), each keeping its own timestamp (CR 613.7b): before anything sees it arrive (CR 603.6a) and its triggers'
    // conditions are checked (CR 603.4). A token was given them as it was made. One judged has those alone of the effects on the
    // object it still is (CR 400.7, 614.12: "continuous effects that already exist and would apply to the permanent").
    match arrival {
        Arrival::Moved if spell => carry_effects(cx, object, id),
        Arrival::Judged if cx.s().effects.iter().any(|e| e.affected == id) => {
            let cards = cx.cards();
            let keep: Vec<bool> = cx.s().effects.iter().map(|e| e.affected != id || (spell && carries(cards, e.kind))).collect();
            // Taken back with the rest of the question: no point of the game, so nothing for the state triggers.
            cx.st().effects_keep(&keep);
        }
        _ => {}
    }
    // The text box it got as it entered, and the one it gave (CR 612.5): over the effects its spell had, which are older.
    texts_exchanged(cx, object, id, text, arrival == Arrival::Judged);
    // Its meld counterpart arrives with it, the one permanent (CR 713.6): part of it from here on.
    if let Some(card) = melded {
        told.push(crate::merge::meld_with(cx, id, card));
    }
    // What the effect putting it there says it is, it is as it arrives (CR 614.12), then what replacement effects say it becomes as
    // it enters (CR 614.1c).
    if let Some(b) = becomes {
        enter_as(cx, id, b);
    }
    if also_becomes != AlsoBecomes::NONE {
        enter_as_also(cx, id, also_becomes);
    }
    if keywords.0 != 0 {
        enter_with_keywords(cx, id, keywords, Duration::Indefinite);
    }
    if !subtypes.is_empty() {
        enter_with_subtypes(cx, id, subtypes);
    }
    if haste_this_turn {
        enter_with_keywords(cx, id, Keywords::of(&[Keyword::Haste]), Duration::EndOfTurn);
    }
    if let Some(made) = entering.copied {
        entered_as_ending_copy(cx, id, made);
    }
    // What it is attached to is a copy from here on: the effect that says so begins as the board is settled (`attached_copies`).
    if let Some((values, lasts)) = attached_is_copy {
        let timestamp = cx.st().timestamp();
        let kind = EffectKind::AttachedIsCopy { values, lasts };
        cx.st().effect_push(ContinuousEffect { source: id, controller, timestamp, affected: id, kind, duration: Duration::Indefinite, words: Words::NONE });
    }
    // The counters it enters with are put on it by its controller, or by the player the effect giving them names (CR 122.6a,
    // 614.1c), announced after its move.
    let mut put = Vec::new();
    if arrival != Arrival::Judged {
        counters::place_arrived(cx, id, controllers_own(entering), controller, &mut put);
        if let Some(theirs) = counters_by_another {
            counters::place_arrived(cx, id, theirs.counts, theirs.by, &mut put);
        }
    }
    // Once every counter it enters with is on it, a hone counter among them (CR 122.1j).
    note_statics(cx, id);
    cx.st().zone_push(Zone::BATTLEFIELD, id);
    if arrival != Arrival::Judged {
        for given in becomes.iter().map(|b| b.what.keywords).chain([keywords]) {
            never_gains_banned(cx, id, given);
        }
        emblem_as_it_arrives(cx, entering, id);
        crate::day_night::as_it_arrives(cx, entering);
        copy_effects_trigger(cx, entering, id);
        // CR 303.4f, 301.5e: it entered attached to something, so it became attached to it.
        told.extend(entered_attached(cx, id));
        // CR 708.3: it entered face down, which the history keeps, as turning it face up later ends that (CR 708.8).
        if face_down {
            told.push(Event::EnteredFaceDown { permanent: id, controller });
        }
        // CR 709.5h: a door unlocked as the Room enters is unlocked all the same ("when you unlock this door" triggers).
        if doors != 0 {
            told.push(Event::DoorUnlocked { permanent: id, door: doors, player: controller });
        }
        // The counters it arrived with were put on it (CR 122.6).
        told.append(&mut put);
    }
    if prepared {
        become_prepared(cx, id);
    }
    id
}

/// `entering` as the replacements of its entry left it (CR 614.12), `change` what they made of its zone change
/// (`entry_replacements`): under whom it enters and whether tapped, the subtypes they add, and the counters it enters with, a
/// planeswalker's loyalty among them, which are counters put on it (CR 122.6, 614.1a) by its controller unless its own effect names another player (CR
/// 122.6a, `Entering::counters_by_another`). So the replacements that change how many are put apply to them, one about who
/// puts them to that player's, the permanent judged as it would exist on the battlefield.
fn as_replaced(cx: &mut Cx, mut entering: Entering, change: &ZoneChange) -> Entering {
    (entering.controller, entering.tapped, entering.subtypes, entering.also_becomes) =
        (change.controller, change.tapped, change.subtypes, change.becomes);
    add_counters(&mut entering, &change.counters);
    let Entering { object, controller, counters, .. } = entering;
    let own = controllers_own(&entering);
    let mut another = entering.counters_by_another;
    entering.counters_remain = counters::remain(cx, entering.object);
    entering.counters = judged_entering(cx, &entering, counters.iter().any(|&n| n > 0), |cx| {
        let Some(theirs) = &mut another else { return counters::entering(cx, object, controller, controller, own) };
        let [mut all, put] = counters::entering_by_each(cx, object, controller, [(controller, own), (theirs.by, theirs.counts)]);
        theirs.counts = put;
        for (n, more) in all.iter_mut().zip(put) {
            *n += more;
        }
        all
    });
    if let Some(theirs) = another
        && theirs.if_none.is_some()
        && theirs.counts.iter().all(|&n| n <= 0)
    {
        entering.chosen_option = theirs.if_none;
    }
    entering.counters_by_another = another;
    entering
}

/// Those of the counters `entering` enters with that its controller puts on it (CR 122.6a): all but another player's.
fn controllers_own(entering: &Entering) -> [i32; CounterKind::COUNT] {
    let mut own = entering.counters;
    if let Some(theirs) = &entering.counters_by_another {
        for (n, not_theirs) in own.iter_mut().zip(theirs.counts) {
            *n -= not_theirs;
        }
    }
    own
}

/// CR 702.145b: whether, it being night, the permanent `entering` would be has daybound and is represented by a double-faced
/// card or token, so that it enters transformed: judged on it front face up as it would exist (CR 614.12) - its card's
/// daybound, or a copy effect's over it (the example under CR 701.27j), which a "loses all abilities" effect takes - as an
/// effect it had as a permanent spell may give or take it (CR 400.7a, `spell_changed`). `may_lose`: a static ability could
/// take its abilities there (`prepare_entry`).
fn enters_by_daybound(cx: &mut Cx, entering: &Entering, may_lose: bool) -> bool {
    if !crate::day_night::night_and_double_faced(cx, entering.object) {
        return false;
    }
    if entering.copy.is_none() && !may_lose && !spell_changed(cx, entering, |_| true) {
        return crate::day_night::enters_transformed(cx, entering.object);
    }
    let face_up = Entering { transformed: false, ..*entering };
    as_it_would_exist(cx, &face_up).chars.has(Keyword::Daybound)
}

/// A permanent about to enter the battlefield as it would exist there (CR 614.12): what the replacement effects that
/// modify how it enters are judged on.
#[derive(Clone)]
pub(crate) struct WouldExist {
    pub object: ObjectId,
    /// How it enters, as the replacements applied so far have made it: what it is judged again from when one changes it.
    pub entering: Entering,
    /// Those of `entering`'s counters that are the zone change's own (`ZoneChange::counters`: Deanna Troi's "enter with an
    /// additional +1/+1 counter"), as it was last judged (`rejudge_entering`).
    pub given: [i32; CounterKind::COUNT],
    pub chars: Chars,
    /// Read before the hypothetical battlefield object is reverted: face,
    /// copy, unlocked Room doors and off-stack X all belong to that object.
    pub mana_value: u32,
    /// It would have lost all its abilities there (CR 613.1f), or a land the abilities of its rules text (CR 305.7).
    pub lost: bool,
    /// The replacement effects it would have been given there as abilities (`AbilityDef::Replacement`), each as it would have
    /// acquired it: so each stays itself (CR 614.5) as the entry is judged again with others gone, and is asked in the words of
    /// the text that gives it (CR 612.3). Empty, so unallocated, for nearly every permanent.
    pub replacements: Box<[layers::GivenReplacement]>,
    /// The words each enchant ability it would have there is read in (`layers::enchant_words`): what an Aura about to enter is
    /// judged by (`attach::Judged`). None, so unallocated, until a text has been changed.
    pub enchants: Option<Box<layers::EnchantWords>>,
}

/// The permanent `entering` would be on the battlefield (CR 614.12): "check the characteristics of the permanent as it
/// would exist on the battlefield, taking into account replacement effects that have already modified how it enters the
/// battlefield ..., continuous effects from the permanent's own static abilities that would apply to it once it's on the
/// battlefield, and continuous effects that already exist and would apply to the permanent." Worked out by putting it on the
/// battlefield for the moment of the question - under the player it enters under, with the face, the copy effect, the
/// choices and the counters the replacements applied so far gave it, and the timestamp of a permanent entering now
/// (CR 613.7d), the latest - and taking that back, so every layer judges it as it would be there, other objects' static
/// abilities and its own alike. Objects entering with it are not there (CR 614.12, 101.4). No resolved effect can name it
/// (CR 611.2c, 400.7) but one a permanent spell carries to the permanent it becomes (CR 400.7a, `spell_changed`), so only
/// those and static abilities change it; callers ask only where one could change the answer.
pub(crate) fn as_it_would_exist(cx: &mut Cx, entering: &Entering) -> WouldExist {
    let id = entering.object;
    let mark = cx.s().mark();
    // It is there only for the question: not yet a permanent its controller controls for what counts them, devotion
    // (`GameState::judged_entering`; CR 614.12, 700.5 and the Theros Gods' ruling). Named before anything of it is worked
    // out, so every pass made for the question is made with it (`layers::PassKey`), and put back as the question reverts.
    let judged = cx.s().judged_entering.replace(Some(id));
    let from = cx.s().obj(id).zone;
    let counters_remain = counters::remain(cx, id);
    let with_them;
    let entering = if counters_remain == entering.counters_remain {
        entering
    } else {
        with_them = Entering { counters_remain, ..*entering };
        &with_them
    };
    // The permanents leaving the battlefield in the same move (CR 101.4: Goblin Welder's sacrifice) are gone as it arrives.
    let leaving: Vec<ObjectId> = cx.s().moving_together.borrow().iter().copied().filter(|&gone| cx.s().obj(gone).zone.is(ZoneKind::Battlefield)).collect();
    let retained_statics = layers::departing_statics(cx.cards(), cx.s(), &cx.g.log, &leaving);
    for gone in leaving {
        if gone != id && cx.s().obj(gone).zone.is(ZoneKind::Battlefield) && cx.s().battlefield().contains(&gone) {
            cx.st().zone_remove(Zone::BATTLEFIELD, gone);
            cx.st().update_obj(gone, |o| o.zone = Zone::GONE);
        }
    }
    for effect in retained_statics {
        cx.st().effect_push(effect);
    }
    cx.st().zone_remove(from, id);
    let stamp = cx.st().timestamp();
    arrive(cx, entering, Arrival::Judged, stamp, &mut Vec::new());
    let chars = layers::chars(cx.cards(), cx.s(), &cx.g.log, id);
    let mana_value = cantrip_api::mana_value_as_permanent(&|c| cx.card(c), cx.s(), id, &chars);
    let lost = layers::lost_all_abilities(cx.cards(), cx.s(), &cx.g.log, id);
    let replacements = if cx.cards().any_granted_replacements == 0 { Vec::new() } else { layers::given_replacements(cx.cards(), cx.s(), &cx.g.log, id, &chars) };
    let enchants = layers::enchant_words(cx.cards(), cx.s(), &cx.g.log, id, &chars);
    cx.s().judged_entering.set(judged);
    cx.st().revert(mark);
    WouldExist { object: id, entering: *entering, given: [0; CounterKind::COUNT], chars, mana_value, lost, replacements: replacements.into(), enchants }
}

/// Makes the spell `o` the face it is cast as, `face`, which is not its card's own: a double-faced card's back face is the face
/// it has up (CR 712.8a-b: "put on the stack with its back face up"), a bestowed Aura what bestow makes of it (CR 702.103b), and
/// any other set of characteristics - an Adventure (CR 716.3b), an Omen, a half (CR 709.3b), a prototyped or a mutating spell -
/// the values it has in place of its card's.
pub(crate) fn put_as_face(cards: &CardTable, o: &mut Obj, face: CardId) {
    if cards.backs[o.card.0 as usize] == Some(face) {
        o.transformed = true;
    } else if cards.auras[o.card.0 as usize] == Some(face) {
        o.bestowed = true;
    } else {
        o.copy = Some(Copiable::of(face));
    }
}

/// Runs `f` with `card` judged as the spell it would be, cast by `player` as `face` (its own card's face where `None`): a
/// spell is put on the stack before its modes and targets are announced (CR 601.2a-c), with the characteristics of the face
/// it is cast as alone (CR 709.3 a split card's half, 716.3 an Adventure, 712.6 a double-faced card's back, 721.3 an Omen)
/// and under its caster's control, so what may be targeted is judged on it there: with every effect that applies to it on
/// the stack - static abilities that read the zone or the controller among them - and none of those on the card where it is
/// (CR 400.7) - but those the spell is given as it is cast: by the way it is cast by (`by`, `GrantedWay::spell_effects`, The
/// Tomb of Aclazotz's "is a Vampire in addition to its other types"; `GrantedWay::gains`; the ability the way itself is, CR
/// 400.7g), and by what gives spells abilities as they are cast (`CardDef::spell_gains`). Worked out by putting it there for the moment of the
/// question, as the cast does, and taking that back. The object is the card's own (no new object), so what `f` asks of
/// `card` it asks of the spell.
pub(crate) fn as_cast<T>(cx: &mut Cx, card: ObjectId, face: Option<CardId>, by: Option<Grant>, player: PlayerId, f: impl FnOnce(&mut Cx) -> T) -> T {
    // The position is the same after: what the layers worked out for it is still good (`GameState::set_derived_aside`).
    let aside = cx.s().set_derived_aside();
    let mark = cx.s().mark();
    let from = cx.s().obj(card).zone;
    // Counters that remain on a card as it moves are not on the spell if it has lost that ability where it is (CR 122.2).
    let uncountered = counters::may_remain(cx, card) && !layers::counters_remain(cx.cards(), cx.s(), &cx.g.log, card);
    cx.st().zone_remove(from, card);
    let cards = cx.cards();
    // The timestamp a spell receives as it is put there (CR 613.7d).
    let timestamp = cx.st().timestamp();
    cx.st().update_obj(card, |o| {
        o.zone = Zone::STACK;
        o.timestamp = timestamp;
        o.controller = player;
        o.cast_from = Some(from.kind());
        o.face_down = false;
        if uncountered {
            o.clear_counters();
        }
        if let Some(face) = face {
            put_as_face(cards, o, face);
        }
    });
    cx.st().zone_push(Zone::STACK, card);
    if cx.s().effects.iter().any(|e| e.affected == card) {
        let keep: Vec<bool> = cx.s().effects.iter().map(|e| e.affected != card).collect();
        cx.st().effects_keep(&keep);
    }
    let ability = AbilityRef { card: face.unwrap_or(cx.s().obj(card).card), index: u8::MAX };
    cx.st().stack_push(crate::actions::stack_item(StackKind::Spell, card, ability, player, &[]));
    crate::permissions::give_way_spell_effects(cx, by, player, card, card);
    crate::permissions::give_spell_gains(cx, player, card);
    note_statics(cx, card);
    let done = f(cx);
    cx.st().revert(mark);
    cx.st().restore_derived(aside);
    done
}

/// Runs `f` with `entering` judged as it would exist on the battlefield (CR 614.12) by every effect that reads it
/// (`Query::chars`, `Query::mana_value`, `Query::lost_all_abilities`): the replacement effects that modify how it enters ("creatures your opponents
/// control enter tapped") and the rules that limit the counters it enters with (CR 122.6). Worked out only where some effect
/// could read it - a replacement effect that could apply, or counters to put on it - and where it could be other than its
/// card's own values where it is: a static ability that could apply to it there (its own or another's), a copy effect or a
/// face it enters with, an effect on it, a Room (CR 709.5: on the battlefield only its unlocked doors), or an X it has as a
/// spell (CR 202.3e: 0 on the battlefield).
///
/// Judged again after each replacement that changes how it enters (`rejudge_entering`).
fn judged_entering<T>(cx: &mut Cx, entering: &Entering, counters: bool, f: impl FnOnce(&mut Cx) -> T) -> T {
    let copy_replaces = copy_over(cx, entering) && entering.copy.is_some_and(|c| crate::replace::copy_replaces(cx, entering_card(cx, entering), &c));
    if !(copy_replaces || crate::replace::possible(cx, Some(entering.object)) || crate::replace::graveyards_replace_entries(cx) || (counters && crate::static_rules::counter_bans_possible(cx.s(), cx.cards())))
    {
        return f(cx);
    }
    if !may_differ_there(cx, entering) {
        return f(cx);
    }
    let would = as_it_would_exist(cx, entering);
    let outer = cx.entering.replace(would);
    let done = f(cx);
    cx.entering = outer;
    done
}

/// Whether the permanent `entering` would be on the battlefield (CR 614.12) could be other than the object it is now where it
/// is: the guard of judging it as it would exist there. A static ability that could apply to it there (its own or another's), a
/// copy effect or a face it enters with, "it's a ...", a subtype it enters with besides, what a replacement says it becomes, an effect on it, a Room,
/// a bestowed spell (no Aura where it isn't that spell's permanent) or an X it has as a spell.
pub(crate) fn may_differ_there(cx: &Cx, entering: &Entering) -> bool {
    let id = entering.object;
    let obj = cx.s().obj(id);
    // The X a spell has where it is counts in its mana value there (`mana_value_of`), and is 0 on the battlefield (CR 202.3e).
    let x = if obj.zone.is(ZoneKind::Stack) { obj.x } else { cx.s().left_stack(id).map_or(0, |item| item.x) };
    layers::static_sources_present(cx.cards(), cx.s())
        || x != 0
        || counters::remain(cx, id)
        || cx.cards().statics[cx.cards().face(obj.card, entering.transformed).0 as usize]
        || entering.copy.is_some()
        || entering.text != 0
        || entering.becomes.is_some()
        || !entering.subtypes.is_empty()
        || entering.also_becomes != AlsoBecomes::NONE
        || obj.copy.is_some()
        || obj.bestowed
        || entering.transformed != obj.transformed
        || entering.flipped != obj.flipped
        || cx.s().effects.iter().any(|e| e.affected == id)
        || cx.cards().get(obj.card).is_room()
}

/// Whether the permanent `entering` describes could have an intrinsic ability that gives it counters as it enters: the guard of
/// `intrinsic_counters`, on the definition it enters with. A face-down permanent has none (CR 708.2a).
fn intrinsic_may_apply(cx: &Cx, entering: &Entering) -> bool {
    counters::intrinsic_possible(cx.card(entering_card(cx, entering)))
}

/// `counts` more counters for `entering` to enter with (CR 122.6).
pub(crate) fn add_counters(entering: &mut Entering, counts: &[i32; CounterKind::COUNT]) {
    for (n, with) in entering.counters.iter_mut().zip(counts) {
        *n += with;
    }
}

/// The counters the permanent `entering` describes enters with because of what it is (`counters::intrinsic`: loyalty, defense,
/// lore), where that is what applies to it now: `would` is it as it would exist there with the replacements applied so far (CR
/// 614.12, 616.1f), or `None` where nothing could make it other than what its definition prints. Its controller chooses their
/// place among those replacements (CR 616.1e), which decides what it enters with where one of them changes what it would be: one
/// that is a creature only while it has loyalty counters (Kaito, Bane of Nightmares) is no planeswalker any more once another
/// has given it one, so its printed loyalty is applied before that or not at all.
pub(crate) fn intrinsic_counters(cx: &Cx, entering: &Entering, would: Option<&Chars>) -> [i32; CounterKind::COUNT] {
    if !intrinsic_may_apply(cx, entering) {
        return [0; CounterKind::COUNT];
    }
    counters::intrinsic(cx.card(entering_card(cx, entering)), entering.copy.and_then(|c| c.stated_loyalty()), would, entering.read_ahead)
}

/// Whether the permanent `entering` describes can't enter the battlefield: it would enter under the control of a player who
/// has left the game, so a card stays in the zone it is in and a token is not created (CR 800.4b), or a static ability keeps
/// it from entering (CR 101.2, 614.17d, `CardDef::permanent_enter_rules`): judged on it as it would exist there
/// (`as_it_would_exist`), with what the replacements applied to its entry so far made of it, worked out only where such an
/// ability is on the battlefield.
pub(crate) fn entry_forbidden(cx: &mut Cx, entering: &Entering) -> bool {
    if !cx.s().in_game(entering.controller) {
        return true;
    }
    let bans = crate::static_rules::permanent_enter_bans(cx);
    if bans.is_empty() {
        return false;
    }
    let would = as_it_would_exist(cx, entering);
    let outer = cx.entering.replace(would);
    let banned = crate::static_rules::permanent_enter_banned(cx, &bans, entering.object);
    cx.entering = outer;
    banned
}

/// `entry_forbidden` of `object`, the permanent judged now as it would exist (`Cx::entering`): asked of an entry after each
/// replacement effect that modified it (CR 614.17c-d, `replace::apply_each`). False of anything not being judged so.
pub(crate) fn judged_entry_forbidden(cx: &Cx, object: ObjectId) -> bool {
    if !cx.entering.as_ref().is_some_and(|w| w.object == object) {
        return false;
    }
    let bans = crate::static_rules::permanent_enter_bans(cx);
    !bans.is_empty() && crate::static_rules::permanent_enter_banned(cx, &bans, object)
}

/// After a replacement has modified how a permanent enters (CR 614.12: "taking into account replacement effects that have
/// already modified how it enters"), the ones after it judge it as it would exist now: under the player it now enters
/// under, tapped or not, with the subtypes they add, as what they say it becomes and with the counters they give it; and one that
/// sends it elsewhere (Containment Priest) leaves it no permanent to judge, so the rest see the card it is. Called by
/// `replace::apply` after each replacement of a zone change.
///
/// One that isn't judged yet, as nothing could make it other than the object it is where it is (`may_differ_there`), is from the
/// moment a replacement adds a subtype to it or says what it becomes: as `enters_as`, how it was about to enter. What put it in
/// `cx.entering` first is left to the caller to take back (`replace::zone_change_of`).
pub(crate) fn rejudge_entering(cx: &mut Cx, change: &ZoneChange, enters_as: Option<&Entering>) {
    let arrives = change.to.is(ZoneKind::Battlefield);
    let (as_judged, given) = match cx.entering.as_ref().filter(|w| w.object == change.object) {
        Some(_) if !arrives => {
            cx.entering = None;
            return;
        }
        Some(would) => (would.entering, would.given),
        None => match enters_as {
            Some(&before) if arrives && (!change.subtypes.is_empty() || change.becomes != AlsoBecomes::NONE) => (before, [0; CounterKind::COUNT]),
            _ => return,
        },
    };
    if change.controller != as_judged.controller
        || change.tapped != as_judged.tapped
        || change.subtypes != as_judged.subtypes
        || change.becomes != as_judged.also_becomes
        || change.counters != given
    {
        let mut entering = Entering {
            controller: change.controller,
            tapped: change.tapped,
            subtypes: change.subtypes,
            also_becomes: change.becomes,
            ..as_judged
        };
        for (kind, n) in entering.counters.iter_mut().enumerate() {
            *n += change.counters[kind] - given[kind];
        }
        cx.entering = None;
        cx.entering = Some(WouldExist { given: change.counters, ..as_it_would_exist(cx, &entering) });
    }
}

/// Who may protect a battle `controller` controls (CR 310.9a, 310.12a), in turn order: for a Siege each opponent still in
/// the game, for a battle of no type its controller alone.
pub fn protector_candidates(cx: &Cx, siege: bool, controller: PlayerId) -> Vec<PlayerId> {
    if siege {
        cx.s().opponents(controller).collect()
    } else if cx.s().player(controller).lost {
        Vec::new()
    } else {
        vec![controller]
    }
}

/// CR 310.9a, 310.12a: a battle's controller chooses its protector as it enters, out of the players its battle type
/// allows, asked only when there is more than one. A choice, not a target. A battle nobody can protect enters with
/// none, and CR 704.5x puts it into its owner's graveyard. Whether it is a battle, and a Siege, is judged on it as it would
/// exist there (CR 614.12), not on its card; only a card that is a battle could make one.
fn choose_protector(cx: &mut Cx, entering: &mut Entering) -> R<()> {
    let def = cx.cards().get(entering_card(cx, entering));
    if !def.is(CardType::Battle) {
        return Ok(());
    }
    let (battle, siege) = if may_differ_there(cx, entering) {
        let there = as_it_would_exist(cx, entering).chars;
        (there.is(CardType::Battle), there.has_subtype(Subtype::Siege))
    } else {
        (true, def.subtypes.has(Subtype::Siege))
    };
    if !battle {
        return Ok(());
    }
    let candidates = protector_candidates(cx, siege, entering.controller);
    entering.protector = match candidates.len() {
        0 => None,
        1 => Some(candidates[0]),
        _ => {
            let ask = RequestKind::ChoosePlayer { source: entering.object, candidates: candidates.clone(), verb: "Protect", amount: 0, subject: None };
            match cx.ask_told(entering.controller, ask)? {
                Answer::Player(p) if candidates.contains(&p) => Some(p),
                _ => Some(candidates[0]),
            }
        }
    };
    Ok(())
}

/// Puts objects onto the battlefield (CR 110.2a): each one's entering replacements are applied, then they all enter
/// at once. An Aura put onto the battlefield without being cast chooses what it enchants as it enters (CR 303.4f),
/// and one with nothing it could enchant stays where it is (CR 303.4g).
pub fn put_onto_battlefield(cx: &mut Cx, objects: &[(ObjectId, PlayerId, bool)], reason: ZoneReason) -> R<Vec<ObjectId>> {
    put_onto_battlefield_with(cx, objects, reason, &[])
}

/// The counters an effect says a permanent enters with (CR 122.6, 614.1c): "return it with a -1/-1 counter on it".
pub fn entry_counters(with: &[(CounterKind, i32)]) -> [i32; CounterKind::COUNT] {
    let mut counters = [0i32; CounterKind::COUNT];
    for &(kind, n) in with {
        counters[kind as usize] += n;
    }
    counters
}

/// `put_onto_battlefield`, each entering with these counters as well (CR 122.6).
pub fn put_onto_battlefield_with(cx: &mut Cx, objects: &[(ObjectId, PlayerId, bool)], reason: ZoneReason, with: &[(CounterKind, i32)]) -> R<Vec<ObjectId>> {
    put_onto_battlefield_along(cx, Vec::new(), objects, reason, with, None)
}

/// `put_onto_battlefield_with`, in one move with these others (CR 101.4): they leave or arrive at the same moment, so what
/// watches either sees the board once, as it was before and after all of it.
pub fn put_onto_battlefield_along(
    cx: &mut Cx,
    moves: Vec<Moving>,
    objects: &[(ObjectId, PlayerId, bool)],
    reason: ZoneReason,
    with: &[(CounterKind, i32)],
    becomes: Option<Becomes>,
) -> R<Vec<ObjectId>> {
    put_onto_battlefield_into(cx, moves, objects, reason, with, becomes, None, &[], &[])
}

/// `put_onto_battlefield` of these objects, each of which enters with the counters the effect putting it there gives it for
/// what it is as it would exist on the battlefield ("if it's a creature", CR 614.1c, 614.12): a replacement effect applied among the
/// others that modify how it enters (`Entering::counters_if`, `replace::entry`). `words` are those of the effect's text (CR 612.2).
pub fn put_onto_battlefield_with_counters_if(cx: &mut Cx, objects: &[(ObjectId, PlayerId, bool)], counters: CountersIf, words: Words) -> R<Vec<ObjectId>> {
    put_onto_battlefield_into(cx, Vec::new(), objects, ZoneReason::Other, &[], None, Some((counters, words)), &[], &[])
}

/// A named player, separately from its entering controller, performs each put (CR 110.2a, 608.2c).
pub fn put_onto_battlefield_by(cx: &mut Cx, objects: &[(ObjectId, PlayerId, bool, PlayerId)], with: &[(CounterKind, i32)]) -> R<Vec<ObjectId>> {
    let rows: Vec<_> = objects.iter().map(|&(id, controller, tapped, _)| (id, controller, tapped)).collect();
    let actors: Vec<_> = objects.iter().map(|&(id, _, _, by)| (id, PutBy::Player(by))).collect();
    put_onto_battlefield_into(cx, Vec::new(), &rows, ZoneReason::Other, with, None, None, &[], &actors)
}

/// `put_onto_battlefield_by` and `return_to_hand_as` in one move (CR 101.4, 608.2c): the cards of `into_hand` go to their
/// owners' hands for `reason` (revealed as `return_to_hand_as` has it) as the others enter, so what watches either sees one
/// event (CR 603.2c). Something that is no longer the object it was is not moved (CR 400.7), nor a phased-out permanent
/// (CR 702.26b).
pub fn put_onto_battlefield_and_into_hand(
    cx: &mut Cx,
    onto: &[(ObjectId, PlayerId, bool, PlayerId)],
    into_hand: &[ObjectId],
    reason: ZoneReason,
    revealed: bool,
) -> R<Vec<ObjectId>> {
    let moves: Vec<Moving> = live_ones(cx, into_hand)
        .into_iter()
        .map(|id| Moving { revealed, reason: Some(reason), ..Moving::to(id, Zone::hand(cx.s().obj(id).owner)) })
        .collect();
    let rows: Vec<_> = onto.iter().map(|&(id, controller, tapped, _)| (id, controller, tapped)).collect();
    let actors: Vec<_> = onto.iter().map(|&(id, _, _, by)| (id, PutBy::Player(by))).collect();
    put_onto_battlefield_into(cx, moves, &rows, ZoneReason::Other, &[], None, None, &[], &actors)
}

fn put_onto_battlefield_into(
    cx: &mut Cx,
    moves: Vec<Moving>,
    objects: &[(ObjectId, PlayerId, bool)],
    reason: ZoneReason,
    with: &[(CounterKind, i32)],
    becomes: Option<Becomes>,
    counters_if: Option<(CountersIf, Words)>,
    attacking: &[(ObjectId, Target)],
    putters: &[(ObjectId, PutBy)],
) -> R<Vec<ObjectId>> {
    let owned = |m: &Moving| cx.s().obj(m.id).controller;
    if several(objects.iter().map(|o| o.1).chain(moves.iter().map(owned))) {
        let moving = moves.iter().map(|m| m.id).chain(objects.iter().map(|o| o.0)).collect();
        return players_in_turn(cx, moving, reason, |cx, judged| {
            entries_in_turn(cx, moves, objects, reason, with, becomes, counters_if, attacking, putters, judged)
        });
    }
    cx.one_event(|cx| {
        let moves = cx.working_out(|cx| entries_into(cx, moves, objects, with, becomes, counters_if, attacking, putters))?;
        Ok(move_together(cx, &moves, reason))
    })
}

/// Whether more than one player is among `players`.
fn several(mut players: impl Iterator<Item = PlayerId>) -> bool {
    players.next().is_some_and(|first| players.any(|p| p != first))
}

/// Permanents of several players put onto the battlefield at once. How a permanent enters is chosen in two steps, what it
/// enters as (`prepare_entry`, CR 616.1b-d) and the other replacements (`entry_replacements`, CR 616.1e), and a player makes every
/// choice of both for theirs before the next player in turn order makes any (CR 101.4, 616.1). `moves_of` works it all out,
/// each player's in turn, `judge_moves` with it; then they all move. None of `moving`, all that moves, is one any of them may
/// choose to move (CR 614.13a).
fn players_in_turn(cx: &mut Cx, moving: Vec<ObjectId>, reason: ZoneReason, moves_of: impl FnOnce(&mut Cx, &mut Vec<Judged>) -> R<Vec<Moving>>) -> R<Vec<ObjectId>> {
    cx.one_event(|cx| {
        cx.instruction(|cx| replace::event(cx, |cx| {
            let mut judged = Vec::new();
            let outer_moving = std::mem::replace(&mut *cx.s().moving_together.borrow_mut(), moving);
            let worked_out = cx.working_out(|cx| {
                let outer_devouring = devours_begin(cx, true);
                let worked_out = moves_of(cx, &mut judged);
                *cx.s().moving_together.borrow_mut() = outer_moving;
                devours_end(cx, outer_devouring, worked_out.is_ok());
                worked_out
            });
            match worked_out {
                Ok(moves) => Ok(move_together_in_event(cx, &moves, reason, Alongside { judged, ..Alongside::default() }).0),
                Err(stop) => {
                    // A question with no answer yet leaves the run to be redone with it.
                    replace::event_stopped(cx);
                    Err(stop)
                }
            }
        }), |done| done.is_ok())
    })
}

/// The countered spell of `moving` leaves the stack for its owner's graveyard, or for the battlefield under `player`'s control
/// as the counterspell's "instead" says (`ZoneChange::countered_to`), which applies before any other replacement (CR 614.15, 616.1a).
///
/// The card then enters as one an effect puts there, not as the spell resolving: it is a new object with no memory of the
/// spell (CR 400.7) - not cast, not kicked, X is 0, face up - so it is put onto the battlefield as a row of its own. The spell
/// ceases to exist as it last was, and nothing links the two (`Obj::became`), as nothing in CR 400.7a-m does. What modifies how
/// it enters is worked out for that object (CR 614.12); a card that can't enter goes to its owner's graveyard after all.
pub(crate) fn countered_onto_battlefield(cx: &mut Cx, moving: Moving, player: PlayerId) -> R<()> {
    cx.one_event(|cx| {
        cx.instruction(|cx| replace::event(cx, |cx| {
            let (moving, proposed) = moving_proposal(cx, moving, ZoneReason::Counter);
            let change = cx.working_out(|cx| replace::zone_change(cx, proposed));
            if !live(cx.s(), moving.id) {
                return Ok(());
            }
            if !change.to.is(ZoneKind::Battlefield) {
                let judged = vec![Judged { id: moving.id, entering: None, change: Some(change) }];
                move_together_in_event(cx, &[moving], ZoneReason::Counter, Alongside { judged, ..Alongside::default() });
                return Ok(());
            }
            let old = cx.s().obj(moving.id).clone();
            if old.face_down {
                // CR 708.9.
                reveal_before_ceasing(cx, vec![(old.owner, moving.id)]);
            }
            cease_to_exist(cx, Zone::STACK, moving.id);
            let mut card = Obj::new(old.card, old.owner, Zone::STACK);
            card.commander = old.commander;
            card.commander_id = old.commander_id;
            let card = cx.st().push_obj(card);
            cx.st().zone_push(Zone::STACK, card);
            let mut moves = match cx.working_out(|cx| entries_into(cx, Vec::new(), &[(card, player, false)], &[], None, None, &[], &[])) {
                Ok(moves) => moves,
                Err(stop) => {
                    // A question with no answer yet leaves the run to be redone with it.
                    replace::event_stopped(cx);
                    return Err(stop);
                }
            };
            // The spell's own "exile it instead" is of the card leaving the stack, wherever it goes.
            for entry in &mut moves {
                (entry.flashback, entry.exile_instead) = (moving.flashback, moving.exile_instead);
            }
            move_together_in_event(cx, &moves, ZoneReason::Other, Alongside::default());
            if live(cx.s(), card) && cx.s().obj(card).zone.is(ZoneKind::Stack) {
                let graveyard = Moving { flashback: moving.flashback, exile_instead: moving.exile_instead, ..Moving::to(card, Zone::graveyard(old.owner)) };
                move_together_in_event(cx, &[graveyard], ZoneReason::Counter, Alongside::default());
            }
            Ok(())
        }), |done| done.is_ok())
    })
}

/// `entries_into` for the permanents of several players, each player's entries and other moves worked out whole in turn order,
/// their replacements with them (`judged`).
#[allow(clippy::too_many_arguments)]
fn entries_in_turn(
    cx: &mut Cx,
    others: Vec<Moving>,
    objects: &[(ObjectId, PlayerId, bool)],
    reason: ZoneReason,
    with: &[(CounterKind, i32)],
    becomes: Option<Becomes>,
    counters_if: Option<(CountersIf, Words)>,
    attacking: &[(ObjectId, Target)],
    putters: &[(ObjectId, PutBy)],
    judged: &mut Vec<Judged>,
) -> R<Vec<Moving>> {
    // What moves with an Aura is nothing it could enchant (CR 303.4f): not a card that stays where it is.
    let bans = crate::static_rules::enter_bans(cx);
    let along = objects.iter().map(|o| o.0).filter(|&id| can_be_put_there(cx, &bans, id));
    let entering: Vec<ObjectId> = others.iter().map(|m| m.id).chain(along).collect();
    let mut moves: Vec<Moving> = Vec::with_capacity(others.len() + objects.len());
    for player in cx.s().apnap() {
        let mut theirs: Vec<Moving> = others.iter().copied().filter(|m| cx.s().obj(m.id).controller == player).collect();
        let entries: Vec<_> = objects.iter().copied().filter(|o| o.1 == player).collect();
        prepare_entries(cx, &mut theirs, &entries, with, becomes, counters_if)?;
        say_how_they_enter(&mut theirs, attacking, putters);
        crate::attach::choose_aura_hosts(cx, &mut theirs, &entering)?;
        judge_moves(cx, &theirs, reason, judged);
        moves.append(&mut theirs);
    }
    // They move in the order listed, whoever chose first.
    moves.sort_by_key(|m| others.iter().map(|m| m.id).chain(objects.iter().map(|o| o.0)).position(|id| id == m.id));
    Ok(moves)
}

/// What the instruction says of each of `moves`: what it attacks as it enters, and who puts it there.
fn say_how_they_enter(moves: &mut [Moving], attacking: &[(ObjectId, Target)], putters: &[(ObjectId, PutBy)]) {
    if !attacking.is_empty() {
        for moving in &mut *moves {
            moving.attacking = attacking.iter().find(|(id, _)| *id == moving.id).map(|&(_, defender)| defender);
        }
    }
    if !putters.is_empty() {
        for moving in moves {
            if let Some((_, by)) = putters.iter().find(|(id, _)| *id == moving.id) { moving.put_by = *by; }
        }
    }
}

/// The moves of `put_onto_battlefield_into`, each entry prepared: `moves`, then those of `objects` that can enter.
fn entries_into(
    cx: &mut Cx,
    mut moves: Vec<Moving>,
    objects: &[(ObjectId, PlayerId, bool)],
    with: &[(CounterKind, i32)],
    becomes: Option<Becomes>,
    counters_if: Option<(CountersIf, Words)>,
    attacking: &[(ObjectId, Target)],
    putters: &[(ObjectId, PutBy)],
) -> R<Vec<Moving>> {
    // What leaves the battlefield in this move is gone as each entering permanent is judged (CR 101.4, 614.12), and nothing
    // that moves in it can be chosen to change zones by what modifies how one enters (CR 614.13a).
    let moving: Vec<ObjectId> =
        if moves.len() + objects.len() > 1 { moves.iter().map(|m| m.id).chain(objects.iter().map(|o| o.0)).collect() } else { Vec::new() };
    let outer_moving = std::mem::replace(&mut *cx.s().moving_together.borrow_mut(), moving);
    let prepared = prepare_entries(cx, &mut moves, objects, with, becomes, counters_if);
    *cx.s().moving_together.borrow_mut() = outer_moving;
    prepared?;
    say_how_they_enter(&mut moves, attacking, putters);
    let entering: Vec<ObjectId> = moves.iter().map(|m| m.id).collect();
    crate::attach::choose_aura_hosts(cx, &mut moves, &entering)?;
    Ok(moves)
}

/// Whether `id` would enter the battlefield as an instant or sorcery card, which can't (CR 304.4, 307.4, 110.4, 400.4a): if
/// one would, it stays in the zone it is in instead. Judged by the face it would enter with - its back face if it enters
/// transformed (CR 712.11a: Esper Origins puts itself there as its Saga back face), its front face otherwise, so a modal
/// double-faced card put onto the battlefield whose front face is an instant or sorcery stays where it is (CR 712.11b) while
/// one played as its land back face enters (CR 712.9) - and a card turned face down to be manifested or cloaked as the
/// face-down creature it then is (CR 701.40a, 701.58a: an instant card may be manifested; turned face up it stays face
/// down, CR 701.40g). The card's own face, not what a copy or type-setting effect would make it as it enters: the example
/// of CR 701.27j, a sorcery face entering as a copy of a creature, still can't.
pub(crate) fn instant_or_sorcery_entering(cx: &Cx, id: ObjectId, transformed: bool) -> bool {
    let obj = cx.s().obj(id);
    if turned_face_down(cx, obj).is_some() {
        return false;
    }
    instant_or_sorcery(cx.card(cx.cards().face(obj.card, transformed)))
}

/// An instant or sorcery card face (CR 304, 307), which no permanent can be (CR 110.4).
pub(crate) fn instant_or_sorcery(def: &CardDef) -> bool {
    def.types.has(CardType::Instant) || def.types.has(CardType::Sorcery)
}

/// Whether an instruction can put `id` onto the battlefield at all, `bans` the static abilities that keep cards from entering.
fn can_be_put_there(cx: &Cx, bans: &[crate::static_rules::RuleText], id: ObjectId) -> bool {
    // A card that has changed zones since it was chosen is a new object, not the one to put onto the battlefield
    // (CR 400.7), as for the other moves of a chosen object. A token that has left the battlefield can't come back to
    // it (CR 111.8): no entering, so nothing of one - an Aura's host among it - is asked.
    if !live(cx.s(), id) || cx.s().obj(id).left_battlefield_token() {
        return false;
    }
    // A card a static ability keeps from entering stays where it is (CR 101.2, 101.3): nothing of its entering is asked
    // or applied, as no entering happens.
    // Nor does an instant or sorcery card (CR 304.4, 307.4).
    !(!bans.is_empty() && crate::static_rules::enter_banned(cx, bans, id)) && !instant_or_sorcery_entering(cx, id, false)
}

/// Each of `objects` prepared to enter (`prepare_entry`) and added to `moves`.
fn prepare_entries(
    cx: &mut Cx,
    moves: &mut Vec<Moving>,
    objects: &[(ObjectId, PlayerId, bool)],
    with: &[(CounterKind, i32)],
    becomes: Option<Becomes>,
    counters_if: Option<(CountersIf, Words)>,
) -> R<()> {
    let bans = crate::static_rules::enter_bans(cx);
    for &(id, controller, tapped) in objects {
        if !can_be_put_there(cx, &bans, id) {
            continue;
        }
        let mut entering = Entering { tapped, counters: entry_counters(with), becomes, counters_if, ..Entering::new(id, controller) };
        prepare_entry(cx, &mut entering)?;
        // One its own daybound turned over as it would enter (CR 702.145b) is judged as that face (CR 304.4, 307.4).
        if entering.transformed && instant_or_sorcery_entering(cx, id, true) {
            continue;
        }
        moves.push(Moving { entering: Some(entering), ..Moving::to(id, Zone::BATTLEFIELD) });
    }
    Ok(())
}

/// Sacrifices permanents and returns cards to the battlefield at the same moment (CR 101.4, 701.21): Goblin Welder's "simultaneously
/// sacrifices the artifact and returns the artifact card". One move, so the returning permanent's entering abilities see the
/// sacrificed one already gone, and the sacrificed one's leaving abilities see its replacement already there; each entering
/// replacement is applied as for any entry (CR 614.12). `player` sacrifices, and the sacrificed are moved for the reason
/// `Sacrifice`; one they can't sacrifice (`sacrificeable`) stays, and the cards are returned all the same (CR 101.2: only that
/// part of the effect does nothing).
pub fn sacrifice_and_return(cx: &mut Cx, player: PlayerId, sacrificed: &[ObjectId], returned: &[(ObjectId, PlayerId)]) -> R<()> {
    let moves: Vec<Moving> = sacrificed
        .iter()
        .copied()
        .filter(|&id| sacrificeable(cx, player, id))
        .map(|id| Moving { reason: Some(ZoneReason::Sacrifice), ..Moving::to(id, Zone::graveyard(cx.s().obj(id).owner)) })
        .collect();
    let arriving: Vec<(ObjectId, PlayerId, bool)> = returned.iter().map(|&(id, p)| (id, p, false)).collect();
    put_onto_battlefield_along(cx, moves, &arriving, ZoneReason::Other, &[], None)?;
    Ok(())
}

/// Puts one object onto the battlefield, with its back face up if it enters transformed (CR 712.11a), and entering with the
/// counters `with` names as well (CR 122.6, 614.1c).
pub fn put_onto_battlefield_as(
    cx: &mut Cx,
    id: ObjectId,
    controller: PlayerId,
    tapped: bool,
    transformed: bool,
    reason: ZoneReason,
    with: &[(CounterKind, i32)],
) -> R<ObjectId> {
    // Only a double-faced card has a back face to enter with: any other stays where it is (CR 712.11a).
    if transformed && cx.cards().backs[cx.s().obj(id).card.0 as usize].is_none() {
        return Ok(id);
    }
    put_one_onto_battlefield(cx, Entering { tapped, counters: entry_counters(with), transformed, ..Entering::new(id, controller) }, reason)
}

/// Puts one object onto the battlefield flipped (CR 710.2): "return it to the battlefield flipped" (Homura, Human Ascendant).
/// Flipped is a status any permanent may have (CR 110.5, 110.5b), so a card that is no flip card enters too, as itself: what it
/// may enter as a copy of can be one (CR 110.5c, 707.3), whose flipped half it then has.
pub fn put_onto_battlefield_flipped(cx: &mut Cx, id: ObjectId, controller: PlayerId) -> R<ObjectId> {
    put_one_onto_battlefield(cx, Entering { flipped: true, ..Entering::new(id, controller) }, ZoneReason::Other)
}

/// Puts the one object `entering` names onto the battlefield as it says it enters.
fn put_one_onto_battlefield(cx: &mut Cx, mut entering: Entering, reason: ZoneReason) -> R<ObjectId> {
    let (id, transformed) = (entering.object, entering.transformed);
    cx.one_event(|cx| {
        // It may have left with a player who left the game at one of its questions (CR 800.4a). Nor does one a static ability keeps
        // from entering (CR 101.2, 101.3), nor an instant or sorcery face (CR 304.4, 307.4).
        if !live(cx.s(), id) || crate::static_rules::cant_enter(cx, id) || instant_or_sorcery_entering(cx, id, transformed) {
            return Ok(id);
        }
        cx.working_out(|cx| prepare_entry(cx, &mut entering))?;
        // Turned over by its own daybound as it would enter (CR 702.145b), it is judged as that face (CR 304.4, 307.4).
        if entering.transformed && !transformed && instant_or_sorcery_entering(cx, id, true) {
            return Ok(id);
        }
        Ok(move_together(cx, &[Moving { entering: Some(entering), ..Moving::to(id, Zone::BATTLEFIELD) }], reason).first().copied().unwrap_or(id))
    })
}

/// Meld (CR 701.42a, 713.6): puts `first` and `second`, the two cards of a meld pair, onto the battlefield under
/// `controller`'s control with their back faces up and combined - one permanent, `first`'s card its own, entering as the
/// pair's combined back face, whose characteristics alone it has (CR 713.5c): its own "enters" replacements are that face's,
/// as a permanent entering as a copy has the copy's (CR 614.12). Only the two cards of one meld pair are melded: a token, a
/// copy of a card, or two cards that are no pair stay where they are (CR 701.42b-c), as do the two where a static ability
/// keeps the permanent from entering (CR 101.2). The melded permanent, if they melded.
pub fn meld(cx: &mut Cx, first: ObjectId, second: ObjectId, controller: PlayerId) -> R<Option<ObjectId>> {
    cx.one_event(|cx| meld_as_one_event(cx, first, second, controller, None))
}

/// `meld`, the melded permanent entering tapped and attacking `defender` (CR 508.4, 110.5b): "It enters tapped and
/// attacking" (Mishra, Claimed by Gix). Outside combat, or with nothing to attack (`Target::None`), it is only tapped.
pub fn meld_attacking(cx: &mut Cx, first: ObjectId, second: ObjectId, controller: PlayerId, defender: Target) -> R<Option<ObjectId>> {
    cx.one_event(|cx| meld_as_one_event(cx, first, second, controller, Some(defender)))
}

/// `attacking`: what the melded permanent enters tapped and attacking, if it enters so.
fn meld_as_one_event(cx: &mut Cx, first: ObjectId, second: ObjectId, controller: PlayerId, attacking: Option<Target>) -> R<Option<ObjectId>> {
    if first == second || !live(cx.s(), first) || !live(cx.s(), second) {
        return Ok(None);
    }
    let (a, b) = (cx.s().obj(first).clone(), cx.s().obj(second).clone());
    let pair = |x: &Obj, y: &Obj| !x.token && !x.card_copy && cx.card(x.card).meld.is_some_and(|m| m.with == cx.card(y.card).name);
    let Some(into) = cx.card(a.card).meld.filter(|_| pair(&a, &b) && pair(&b, &a)).map(|m| cx.cards().id_of(m.into)) else {
        return Ok(None);
    };
    if crate::static_rules::cant_enter(cx, first) {
        return Ok(None);
    }
    let mut entering = Entering { copy: Some(Copiable::of(into)), melded: Some(second), tapped: attacking.is_some(), ..Entering::new(first, controller) };
    cx.working_out(|cx| prepare_entry(cx, &mut entering))?;
    let entered = move_together(cx, &[Moving { entering: Some(entering), attacking, ..Moving::to(first, Zone::BATTLEFIELD) }], ZoneReason::Other);
    Ok(entered.first().copied().filter(|&id| cx.s().obj(id).zone.is(ZoneKind::Battlefield) && cx.s().merge_of(id).is_some()))
}

/// The continuous effects an effect putting `id` onto the battlefield gives it as it enters (`EntersAs`, CR 614.12, 613.1c-d,
/// 613.1f): its name (layer 3), its types (layer 4) and colors (layer 5), then the abilities it loses and gains (layer 6), for as long as it is this object (CR
/// 611.2a, 400.7). They are the parts of one effect, at one timestamp (CR 613.7b), applied together in each layer
/// (`layers::apply_parts`): an effect that depends on its being an Aura or a creature waits for all of it (CR 613.8b). Its source is
/// the permanent itself, under its controller: none of these reads either.
fn enter_as(cx: &mut Cx, id: ObjectId, b: Becomes) {
    let controller = cx.s().obj(id).controller;
    let mut kinds = Vec::new();
    kinds.extend(b.what.name.map(EffectKind::SetName));
    // "It's an Aura enchantment": an enchantment alone, whose enchantment type is Aura alone (CR 205.1a).
    if b.what.aura {
        kinds.push(EffectKind::SetTypes(TypeSet::of(&[CardType::Enchantment])));
        kinds.push(EffectKind::LoseSubtypesOf(CardType::Enchantment));
        kinds.push(EffectKind::AddSubtype(Subtype::Aura));
    } else {
        if let Some(types) = b.what.types {
            kinds.push(EffectKind::SetTypes(types));
        }
        // "It's a Robot artifact creature" (CR 205.1b): the types gained, every other card type kept.
        if b.what.adds_types != TypeSet::of(&[]) {
            kinds.push(EffectKind::AddTypes(b.what.adds_types));
        }
        // "(They lose all other types and subtypes.)": then the subtypes it gains (CR 205.1a).
        kinds.extend(b.what.loses_subtypes_of.iter().map(|&t| EffectKind::LoseSubtypesOf(t)));
        kinds.extend(b.what.subtypes.iter().map(|&s| EffectKind::AddSubtype(b.words.subtype(s))));
    }
    // "It's green. (It loses its other colors.)" (CR 105.3): these alone, then any it has besides them.
    if let Some(colors) = b.what.colors {
        kinds.push(EffectKind::SetColors(b.words.colors(colors)));
    }
    if !b.what.adds_colors.is_empty() {
        kinds.push(EffectKind::AddColors(b.words.colors(b.what.adds_colors)));
    }
    if b.what.loses_other_abilities {
        kinds.push(EffectKind::LoseAllAbilities);
    }
    // The enchant ability its card describes; a card that describes none gives none.
    if b.what.aura && cx.card(b.card).becomes_aura_enchant.is_some() {
        kinds.push(EffectKind::Enchant(b.card));
    }
    // Only abilities its card lists: an index past its `delayed` list names no ability, and gives none.
    let listed = cx.card(b.card).delayed.len();
    kinds.extend(
        b.what.abilities.iter().filter(|&&i| usize::from(i) < listed).map(|&i| EffectKind::AddAbility(AbilityRef::delayed(b.card, i))),
    );
    // "It's a 3/3 ... creature with flying": the keywords it gains (layer 6), then its power and toughness (layer 7b).
    if b.what.keywords != Keywords::of(&[]) {
        kinds.push(EffectKind::AddKeywords(b.what.keywords));
    }
    if let Some((power, toughness)) = b.what.power_toughness {
        kinds.push(EffectKind::SetPt(power, toughness));
    }
    if kinds.is_empty() {
        return;
    }
    let timestamp = cx.st().timestamp();
    for kind in kinds {
        // An ability it gains, an enchant ability too, is the text's that puts it onto the battlefield so (CR 611.2c, 612.1).
        let words = if matches!(kind, EffectKind::AddAbility(_) | EffectKind::Enchant(_)) { b.words } else { Words::NONE };
        cx.st().effect_push(cantrip_state::ContinuousEffect {
            source: id,
            controller,
            timestamp,
            affected: id,
            kind,
            duration: Duration::Indefinite,
            words,
        });
        // A static ability given to it that affects other objects makes it a source of static abilities.
        if let EffectKind::AddAbility(ability) = kind
            && matches!(cx.cards().ability(ability), AbilityDef::Static(s) if !s.own)
        {
            cx.st().see_statics();
        }
    }
}

/// CR 113.11: of the keywords `given` that the effect putting `id` onto the battlefield says it has (`enter_as`), or that a replacement
/// effect has it enter with (`Entering::keywords`: a kicked Faerie Squadron's flying), those something there
/// says it can't have are a part of that effect that doesn't apply, now or once the ban has ended - as `Cx::add_effect` has it of an
/// effect on a permanent already there. Judged once it has arrived as all it is, so as a creature where the effect makes it one.
fn never_gains_banned(cx: &mut Cx, id: ObjectId, given: Keywords) {
    if given.0 == 0 {
        return;
    }
    let banned = layers::banned_keywords(cx.cards(), cx.s(), &cx.g.log, id);
    if given.0 & banned.0 == 0 {
        return;
    }
    // The newest on it: what its spell carried along with it is older, and had begun before (CR 400.7a).
    let Some(at) = cx.s().effects.iter().rposition(|e| e.affected == id && e.kind == EffectKind::AddKeywords(given)) else { return };
    let effect = cx.s().effects[at];
    match Keywords(given.0 & !banned.0) {
        Keywords(0) => cx.st().effects_retain(|e| *e != effect),
        left => cx.st().effect_set(at, ContinuousEffect { kind: EffectKind::AddKeywords(left), ..effect }),
    }
}

/// Puts one object onto the battlefield as an effect says it is (`Game::put_onto_battlefield_as`, CR 614.12): the batch of
/// one. The permanent, or None if it did not enter.
pub fn put_onto_battlefield_becoming(cx: &mut Cx, id: ObjectId, controller: PlayerId, becomes: Becomes) -> R<Option<ObjectId>> {
    Ok(put_onto_battlefield_becoming_all(cx, &[(id, controller, becomes.what.tapped)], &[], becomes)?.first().copied())
}

/// Puts objects onto the battlefield together as an effect says they are (`Game::put_all_onto_battlefield_becoming`, CR 110.2a,
/// 614.12): each one's entering replacements judged on it as that (`as_it_would_exist`), as an Aura choosing what it enchants as
/// it enters and staying where it is with nothing to enchant (CR 303.4f-g), and all arriving as that in one move, each with the counters `with` names (CR 122.6, 614.1c). A card a
/// static ability keeps from entering stays where it is (CR 101.2, 101.3), judged as the card it is there, not as what the
/// effect would make it (Grafdigger's Cage's ruling); nor does an instant or sorcery card, whatever the effect says it is
/// (CR 304.4, 307.4). The permanents that entered.
pub fn put_onto_battlefield_becoming_all(cx: &mut Cx, objects: &[(ObjectId, PlayerId, bool)], with: &[(CounterKind, i32)], becomes: Becomes) -> R<Vec<ObjectId>> {
    let moved = put_onto_battlefield_along(cx, Vec::new(), objects, ZoneReason::Other, with, Some(becomes))?;
    Ok(moved.into_iter().filter(|&n| live(cx.s(), n) && cx.s().obj(n).zone.is(ZoneKind::Battlefield)).collect())
}

/// Puts one object onto the battlefield attached to `host` (`Game::put_onto_battlefield_attached`): the batch of one
/// (`put_all_onto_battlefield_attached`). The permanent, or None if it did not enter.
pub fn put_onto_battlefield_attached(cx: &mut Cx, id: ObjectId, controller: PlayerId, host: ObjectId) -> R<Option<ObjectId>> {
    Ok(put_all_onto_battlefield_attached(cx, &[(id, controller, host)])?.first().copied().flatten())
}

/// Puts objects onto the battlefield together, each under the player given and attached to the host given
/// (`Game::put_all_onto_battlefield_attached`, CR 303.4f, 303.4i, 301.5e, 101.4): the effect names what each Aura enchants, so
/// nothing is chosen (the choice of `choose_aura_hosts` is for an effect that does not), and they all arrive in one move, one
/// event (CR 603.6a: a "one or more" ability sees them once).
///
/// Each one's entering replacements see it attached to its host, as it would exist on the battlefield (CR 614.12), and each is
/// judged so under its controller against the game as it is before any of them moves: an Aura its host is not a legal object
/// for - by its enchant abilities, because it has protection from the Aura, because it is gone (CR 400.7), or because it is
/// itself one of the objects entering - stays where it is (CR 303.4i), while the others enter. What the ones entering together
/// do to one another's hosts once there (an Aura that gives its creature protection from another) is the state-based actions'
/// to judge (CR 704.5m). An Equipment enters attached only if it could equip its host, unattached otherwise (CR 301.5e), and
/// anything else enters unattached (CR 303.4h). A card a static ability keeps from entering stays where it is (CR 101.2,
/// 101.3), as does an instant or sorcery card (CR 304.4, 307.4). For each object in order, the permanent, or None if it did not
/// enter.
pub fn put_all_onto_battlefield_attached(cx: &mut Cx, objects: &[(ObjectId, PlayerId, ObjectId)]) -> R<Vec<Option<ObjectId>>> {
    let objects: Vec<_> = objects.iter().map(|&(id, controller, host)| (id, controller, Target::Object(host))).collect();
    cx.one_event(|cx| put_attached_as_one_event(cx, &objects))
}

/// `id` onto the battlefield attached to `host` and `into_hand` to its owner's hand, in one move
/// (`Game::put_onto_battlefield_attached_and_into_hand`, CR 701.12a, 702.65b): the entry is prepared and judged as
/// `put_all_onto_battlefield_attached`'s are, and if it stays where it is, or `into_hand` is no longer a permanent that can move
/// (CR 400.7, 702.26b), nothing moves. The permanent, or None if nothing was exchanged.
pub fn put_onto_battlefield_attached_and_into_hand(cx: &mut Cx, id: ObjectId, controller: PlayerId, host: ObjectId, into_hand: ObjectId) -> R<Option<ObjectId>> {
    cx.one_event(|cx| {
        if live_ones(cx, &[into_hand]).is_empty() || !cx.s().obj(into_hand).zone.is(ZoneKind::Battlefield) {
            return Ok(None);
        }
        let mut moves = cx.working_out(|cx| attached_moves(cx, &[(id, controller, Target::Object(host))], None))?;
        if moves.is_empty() {
            return Ok(None);
        }
        moves.push(Moving::to(into_hand, Zone::hand(cx.s().obj(into_hand).owner)));
        move_together(cx, &moves, ZoneReason::Other);
        Ok(cx.s().obj(id).became.filter(|&n| live(cx.s(), n) && cx.s().obj(n).zone.is(ZoneKind::Battlefield)))
    })
}

/// Puts one object onto the battlefield attached to `player` (`Game::put_onto_battlefield_attached_to_player`, CR 303.4f, 303.4i),
/// judged and moved as one attached to an object is (`put_all_onto_battlefield_attached`): an Aura that can't enchant that player - by
/// its enchant abilities, because they have protection from it, because they have left the game - stays where it is, and anything else
/// enters unattached (CR 303.4h). The permanent, or None if it did not enter.
pub fn put_onto_battlefield_attached_to_player(cx: &mut Cx, id: ObjectId, controller: PlayerId, player: PlayerId) -> R<Option<ObjectId>> {
    Ok(cx.one_event(|cx| put_attached_as_one_event(cx, &[(id, controller, Target::Player(player))]))?.first().copied().flatten())
}

/// Puts one object onto the battlefield with its back face up, attached to `host`, an object or a player
/// (`Game::put_onto_battlefield_transformed_attached`, CR 712.11a): judged on its host as that face, as it would exist on the
/// battlefield (CR 614.12). An Aura `host` is not a legal object for stays where it is (CR 303.4i), as does a card with no back face
/// (CR 712.11a) or one whose back face is an instant or sorcery (CR 712.11b). The permanent, or None if it did not enter.
pub fn put_onto_battlefield_transformed_attached(cx: &mut Cx, id: ObjectId, controller: PlayerId, host: Target) -> R<Option<ObjectId>> {
    if cx.cards().backs[cx.s().obj(id).card.0 as usize].is_none() {
        return Ok(None);
    }
    cx.one_event(|cx| {
        if !live(cx.s(), id) || crate::static_rules::cant_enter(cx, id) || instant_or_sorcery_entering(cx, id, true) {
            return Ok(None);
        }
        let mut entering = Entering { transformed: true, attach: host.object(), attach_player: host.player(), ..Entering::new(id, controller) };
        cx.working_out(|cx| prepare_entry(cx, &mut entering))?;
        match attached_entry(cx, &entering, &[id]) {
            AttachedEntry::Stays => return Ok(None),
            AttachedEntry::Unattached => (entering.attach, entering.attach_player) = (None, None),
            AttachedEntry::Attached => {}
        }
        let new = move_together(cx, &[Moving { entering: Some(entering), ..Moving::to(id, Zone::BATTLEFIELD) }], ZoneReason::Other).first().copied();
        Ok(new.filter(|&n| live(cx.s(), n) && cx.s().obj(n).zone.is(ZoneKind::Battlefield)))
    })
}

fn put_attached_as_one_event(cx: &mut Cx, objects: &[(ObjectId, PlayerId, Target)]) -> R<Vec<Option<ObjectId>>> {
    // An object moves once however many times it is named (CR 400.7), with the first host named.
    let named: Vec<(usize, (ObjectId, PlayerId, Target))> =
        objects.iter().copied().enumerate().filter(|&(i, (id, _, _))| !objects[..i].iter().any(|o| o.0 == id)).collect();
    let new = if several(objects.iter().map(|o| o.1)) {
        let entering: Vec<ObjectId> = named.iter().map(|(_, o)| o.0).collect();
        players_in_turn(cx, entering.clone(), ZoneReason::Other, |cx, judged| {
            let mut moves = Vec::with_capacity(named.len());
            for player in cx.s().apnap() {
                let theirs: Vec<_> = named.iter().map(|&(_, o)| o).filter(|o| o.1 == player).collect();
                let theirs = attached_moves(cx, &theirs, Some(&entering))?;
                judge_moves(cx, &theirs, ZoneReason::Other, judged);
                moves.extend(theirs);
            }
            // They move in the order listed, whoever chose first.
            moves.sort_by_key(|m| named.iter().position(|(_, o)| o.0 == m.id));
            Ok(moves)
        })?
    } else {
        let listed: Vec<_> = named.iter().map(|&(_, o)| o).collect();
        let moves = cx.working_out(|cx| attached_moves(cx, &listed, None))?;
        if moves.is_empty() { Vec::new() } else { move_together(cx, &moves, ZoneReason::Other) }
    };
    let mut out = vec![None; objects.len()];
    for (i, (id, _, _)) in named {
        out[i] = cx.s().obj(id).became.filter(|&n| new.contains(&n) && live(cx.s(), n) && cx.s().obj(n).zone.is(ZoneKind::Battlefield));
    }
    Ok(out)
}

/// The moves of `put_attached_as_one_event`, each entry prepared and judged on its host: of those of `objects` that can
/// enter. `entering` is everything entering with them, where that is more than these.
fn attached_moves(cx: &mut Cx, objects: &[(ObjectId, PlayerId, Target)], entering: Option<&[ObjectId]>) -> R<Vec<Moving>> {
    let bans = crate::static_rules::enter_bans(cx);
    let mut prepared: Vec<Entering> = Vec::with_capacity(objects.len());
    for &(id, controller, host) in objects {
        let Some(mut entering) = entering_attached(cx, &bans, id, controller, host) else { continue };
        prepare_entry(cx, &mut entering)?;
        if entering.transformed && instant_or_sorcery_entering(cx, id, true) {
            continue;
        }
        prepared.push(entering);
    }
    let these: Vec<ObjectId> = prepared.iter().map(|e| e.object).collect();
    let mut moves: Vec<Moving> = Vec::with_capacity(prepared.len());
    for mut e in prepared {
        match attached_entry(cx, &e, entering.unwrap_or(&these)) {
            AttachedEntry::Stays => continue,
            AttachedEntry::Unattached => (e.attach, e.attach_player) = (None, None),
            AttachedEntry::Attached => {}
        }
        moves.push(Moving { entering: Some(e), ..Moving::to(e.object, Zone::BATTLEFIELD) });
    }
    Ok(moves)
}

/// How an object put onto the battlefield attached to a host (an object or a player) the effect names enters (CR 303.4i, 301.5e, 303.4h).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AttachedEntry {
    /// Attached to its host.
    Attached,
    /// Unattached: an Equipment that could not equip its host, or anything that is neither Aura nor Equipment.
    Unattached,
    /// Not at all: an Aura its host is not a legal object for stays where it is.
    Stays,
}

/// `id` about to be put onto the battlefield under `controller` attached to `host`, before its own entering replacements
/// are applied (`prepare_entry`): None if it can't be put there at all - it is no longer the object it was (CR 400.7), one of
/// `bans` (`static_rules::enter_bans`) keeps it where it is (CR 101.2, 101.3), or it is an instant or sorcery card (CR 304.4,
/// 307.4). Shared by the move (`put_all_onto_battlefield_attached`) and the question asked before it (`could_enter_attached`).
fn entering_attached(cx: &Cx, bans: &[crate::static_rules::RuleText], id: ObjectId, controller: PlayerId, host: Target) -> Option<Entering> {
    if !live(cx.s(), id) || (!bans.is_empty() && crate::static_rules::enter_banned(cx, bans, id)) || instant_or_sorcery_entering(cx, id, false) {
        return None;
    }
    Some(Entering { attach: host.object(), attach_player: host.player(), ..Entering::new(id, controller) })
}

/// How `entering` (attached to its host, `Entering::attach`) would enter, judged on it as it would exist on the battlefield
/// (CR 614.12) - seeing it attached to its host - against the game as it is before it moves, `entering_ids` the objects
/// entering with it (`attach::enters_attachable`), or attached to a player (`Entering::attach_player`: an Aura spell resolving,
/// CR 608.3c, or a player the effect names, `put_onto_battlefield_attached_to_player`; `attach::enters_attachable_to_player`).
/// The one judgement of the move (`put_all_onto_battlefield_attached`), of the question asked before it (`could_enter_attached`)
/// and of an Aura spell resolving (CR 303.4i, `resolve`).
pub(crate) fn attached_entry(cx: &mut Cx, entering: &Entering, entering_ids: &[ObjectId]) -> AttachedEntry {
    if entering.attach.is_none() && entering.attach_player.is_none() {
        return AttachedEntry::Unattached;
    }
    let prospective = as_it_would_exist(cx, entering);
    let attachable = match (entering.attach, entering.attach_player) {
        (Some(host), _) => crate::attach::enters_attachable(cx, entering.object, &prospective, entering.controller, prospective.mana_value, host, entering_ids),
        (None, Some(player)) => crate::attach::enters_attachable_to_player(cx, entering.object, &prospective, entering.controller, prospective.mana_value, player),
        (None, None) => false,
    };
    match (attachable, prospective.chars.has_subtype(Subtype::Aura)) {
        (true, _) => AttachedEntry::Attached,
        (false, true) => AttachedEntry::Stays,
        (false, false) => AttachedEntry::Unattached,
    }
}

/// Whether `object`, from wherever it is, could be put onto the battlefield under `controller` attached to `host` now
/// (`Game::could_enter_attached`): what `put_onto_battlefield_attached` would do with it, asked before it is chosen. It can
/// be put there (`entering_attached`), and as it would exist there it could be attached to `host` (`attached_entry`): an
/// Aura one its enchant abilities allow (CR 303.4f, 702.5a), that has no protection from it (CR 702.16c), that is not the
/// Aura itself, and while the Aura would be no creature (CR 303.4d); hexproof does not matter, as it is not targeted. Judged
/// as the move judges it, with nothing entering beside it. The one step of the move it leaves out is the object's own
/// entering replacements (`prepare_entry`), whose choices (CR 614.12a: a Clone's copy, read ahead, a battle's protector) are
/// made as it moves and can't be asked before it is chosen.
pub fn could_enter_attached(cx: &mut Cx, object: ObjectId, controller: PlayerId, host: ObjectId) -> bool {
    let bans = crate::static_rules::enter_bans(cx);
    entering_attached(cx, &bans, object, controller, Target::Object(host))
        .is_some_and(|entering| !entry_forbidden(cx, &entering) && attached_entry(cx, &entering, &[object]) == AttachedEntry::Attached)
}

/// Whether the Aura card `aura`, from wherever it is, could enchant the permanent `host` under `controller` (`Game::could_enchant`):
/// `host` as it is, or as it last was on the battlefield if it has left or phased out (CR 608.2h). The judgement is the entry's own
/// (`attached_entry`), but not whether the card can be put there (`entering_attached`): a card kept in the library can still be one
/// that could enchant it.
pub fn could_enchant(cx: &mut Cx, aura: ObjectId, controller: PlayerId, host: ObjectId) -> bool {
    if !live(cx.s(), aura) {
        return false;
    }
    let entering = Entering { attach: Some(host), ..Entering::new(aura, controller) };
    as_it_last_was(cx, host, |cx| attached_entry(cx, &entering, &[aura]) == AttachedEntry::Attached)
}

/// Runs `f` with the permanent `id`, if it has left the battlefield or phased out, there as it last was (CR 608.2h): every read of it
/// is of its last-known row, which its characteristics, its controller, what was attached to it and what forbade enchanting it
/// (`LastKnown::cant_be_enchanted`) are read from. It is among no zone's objects, so nothing counts it or has an effect of it.
/// Worked out by changing the object for the moment of the question, and taking that back.
fn as_it_last_was<T>(cx: &mut Cx, id: ObjectId, f: impl FnOnce(&mut Cx) -> T) -> T {
    let obj = cx.s().obj(id);
    let Some(row) = obj.last_known.or(obj.marks.phased.map(|p| p.last_known)) else { return f(cx) };
    let aside = cx.s().set_derived_aside();
    let mark = cx.s().mark();
    cx.st().update_obj(id, |o| {
        o.zone = Zone::BATTLEFIELD;
        o.became = None;
        o.marks.phased = None;
        o.last_known = Some(row);
    });
    let done = f(cx);
    cx.st().revert(mark);
    cx.st().restore_derived(aside);
    done
}

/// Whether the card `object`, from wherever it is, could be put onto the battlefield under `controller` now (`Game::could_enter`):
/// it can be put there at all (`can_be_put_there`, `entry_forbidden`), and an Aura - judged as it would exist there (CR 614.12) -
/// has something it could enchant (`attach::aura_hosts`, CR 303.4f-g). As with `could_enter_attached`, nothing enters beside it.
///
/// With a static ability on the battlefield that keeps permanents out for what they would be there (Worms of the Earth), the
/// replacements that modify how it enters decide that too (CR 614.17d, 616.1), by choices made only as it enters: a Clone is the
/// Dryad Arbor Mystic Reflection makes of it, whichever applies first, unless it copies a crewed Vehicle before that and is no creature
/// any more. Then its entry is tried, every way its choices could go (`speculate::some_way_moves`).
pub fn could_enter(cx: &mut Cx, object: ObjectId, controller: PlayerId) -> bool {
    let bans = crate::static_rules::enter_bans(cx);
    let entering = Entering::new(object, controller);
    if !can_be_put_there(cx, &bans, object) || entry_forbidden(cx, &entering) {
        return false;
    }
    if !crate::static_rules::permanent_enter_bans(cx).is_empty() {
        return crate::speculate::some_way_moves(cx, object, &|cx| put_onto_battlefield(cx, &[(object, controller, false)], ZoneReason::Other).map(drop));
    }
    if cx.card(entering_card(cx, &entering)).enchant.is_none() {
        return true;
    }
    let would = as_it_would_exist(cx, &entering);
    !would.chars.has_subtype(Subtype::Aura) || !crate::attach::aura_hosts(cx, object, &would, controller, would.mana_value, &[object]).is_empty()
}

/// `could_enter` of a card put there face down (`Game::could_enter_face_down`, `put_onto_battlefield_face_down_as`), a card of any
/// type: only a static ability that keeps cards or permanents from entering can stop it, which judges the face-down card and the
/// face-down permanent (CR 708.3, 701.40f). Tried as the move makes it, where there is one.
pub fn could_enter_face_down(cx: &mut Cx, object: ObjectId, controller: PlayerId, values: CardId) -> bool {
    let obj = cx.s().obj(object);
    if !live(cx.s(), object) || obj.left_battlefield_token() || obj.zone.is(ZoneKind::Battlefield) || !cx.s().in_game(controller) {
        return false;
    }
    if crate::static_rules::enter_bans(cx).is_empty() && crate::static_rules::permanent_enter_bans(cx).is_empty() {
        return true;
    }
    crate::speculate::some_way_moves(cx, object, &|cx| put_onto_battlefield_face_down_as(cx, object, controller, values).map(drop))
}

/// Transforms a permanent (CR 701.27a): its other face is up. The same object, so nothing about it is new (CR 712.15)
/// but its timestamp (CR 613.7g, `turn_over`).
/// Only a double-faced card on the battlefield transforms; a copy of one does not (CR 701.27d).
///
/// A permanent with daybound or nightbound "can't transform except due to its daybound (nightbound) ability"
/// (CR 702.145b, 702.145e): day and night turn it over (`turn_over`), no effect does.
///
/// `by` is the spell or ability whose instruction this is, when the caller names it (`Game::transform_by`); otherwise the
/// one resolving (`Cx::resolving`), so the rule below holds for every caller.
pub fn transform(cx: &mut Cx, id: ObjectId, by: Option<&StackItem>) -> R<()> {
    turn_over_as_told(cx, id, by, Event::Transformed { object: id }).map(|_| ())
}

/// Converts a permanent (CR 701.28a): its other face is up, by every rule that transforming follows (CR 701.27a-g, 712.7, 712.15) -
/// the same turning over (`turn_over_as_told`), another game action to what watches it (`Event::Converted`). Whether it
/// converted, for "convert it. If you do, ..." (CR 608.2c).
pub fn convert(cx: &mut Cx, id: ObjectId) -> R<bool> {
    turn_over_as_told(cx, id, None, Event::Converted { object: id })
}

/// Carries out an instruction to transform or to convert a permanent, whichever `event` records (CR 701.27, 701.28). What stops
/// the one stops the other: a permanent that can't transform can't convert (CR 701.28g), and one its own ability would
/// turn over that has done either since is not turned over again (CR 701.27g, 701.28f). Whether it was turned over.
fn turn_over_as_told(cx: &mut Cx, id: ObjectId, by: Option<&StackItem>, event: Event) -> R<bool> {
    let by = by.copied().or_else(|| cx.resolving().copied());
    if !live(cx.s(), id)
        || crate::day_night::role(cx.chars(id).keywords).is_some()
        || by.is_some_and(|item| transformed_since(cx, &item, id))
    {
        return Ok(false);
    }
    turn_over_recording(cx, id, event)
}

/// Flips a permanent (CR 710.4: "Flipping a permanent is a one-way process. Once a permanent is flipped, it's impossible for it to
/// become unflipped"): one that is flipped already stays so, and nothing happens. It is the same object - its counters, damage,
/// attachments and the effects on it stay as they are - and its timestamp too, which only transforming and converting renew (CR
/// 613.7g). From now on the layers start from the flipped half (CR 613.1, `CardTable::half_up`), so an essence that is no
/// creature leaves combat (CR 506.4) and an Aura that can't enchant it falls off (CR 704.5m) as for any other change of
/// characteristics.
///
/// Flipped is a status (CR 110.5), which any permanent can have (CR 110.5b-c): one that is no flip card, or is face down,
/// keeps it with nothing to show for it until it is one with a flipped half to use. No copiable value either (CR 707.2).
pub fn flip(cx: &mut Cx, id: ObjectId) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || cx.s().obj(id).flipped {
        return;
    }
    cx.st().update_obj(id, |o| o.flipped = true);
    note_statics(cx, id);
    cx.emit(Event::Flipped { object: id });
}

/// CR 701.27g: "If an activated or triggered ability of a permanent that isn't a delayed triggered ability of that
/// permanent tries to transform it, the permanent does so only if it hasn't transformed or converted since the ability
/// was put onto the stack. If a delayed triggered ability of a permanent tries to transform that permanent, the permanent
/// does so only if it hasn't transformed or converted since that delayed triggered ability was created." The resolving
/// ability's `StackItem::since` is the history's head at that moment (`Delayed::since` for a delayed one), so the question
/// is whether the history has recorded the permanent transforming or converting from there on (CR 701.28f says the same of
/// converting). An ability of another object, and a
/// spell, transform it whatever has happened (Tetzin's "transform up to one other target double-faced artifact"). The same
/// object only: one that left and came back is a new object (CR 400.7), and the instruction finds nothing to transform.
/// Aang, at the Crossroads's delayed ability (its 2025-10-02 ruling); the activated transforms of the Incubator token,
/// Ulvenwald Oddity, Aang, Swift Savior, Norman Osborn and Temple of the Dead; Dowsing Device's and Cecil, Dark Knight's
/// triggered ones.
fn transformed_since(cx: &Cx, item: &StackItem, id: ObjectId) -> bool {
    item.kind != StackKind::Spell
        && item.object == id
        && History::with_receipts(&cx.g.log, cx.s().turn.number, &cx.s().cost_receipts).all()[(item.since as usize).min(cx.g.log.len())..]
            .iter()
            .any(|r| matches!(r.event, Event::Transformed { object } | Event::Converted { object } if object == id))
}

/// Turns a permanent over as day and night do, transforming it (CR 701.27a, 702.145c): `turn_over_recording`.
pub fn turn_over(cx: &mut Cx, id: ObjectId) -> R<bool> {
    turn_over_recording(cx, id, Event::Transformed { object: id })
}

/// Turns a permanent over (CR 701.27a, 701.28a), once whatever is doing it has established that it may, and records `event`:
/// that it transformed or that it converted.
///
/// CR 701.27i: "If a double-faced permanent would have an 'As [this permanent] transforms . . .' ability after it transforms or
/// converts, that ability is applied while that permanent is transforming or converting, not afterward." So the ability
/// is read from the permanent as it is once turned over - the face now up (`CardDef::as_transforms`), unless it has lost
/// all its abilities there (CR 613.1f) - and applied here, before the transformation's event, by whatever turned it
/// over. Entering the battlefield transformed is no transformation (CR 712.11a) and never comes here.
///
/// Only a permanent represented by a double-faced card or token transforms (CR 701.27a, 701.27d, 712.7): a card with a
/// copy effect on it is still that card (Glasspool Mimic as a copy of a daybound creature), and stays that copy with its
/// other face up (CR 707.2); a token made as a copy of a double-faced permanent is double-faced, each face under its
/// exceptions (CR 707.8a); a token made of one face alone is not, nor is a face-down permanent. Nor does one transform
/// whose other face is an instant or sorcery face (CR 701.27e), or that a static ability says can't (CR 101.2,
/// `CardDef::transform_bans`). Whether it turned over.
fn turn_over_recording(cx: &mut Cx, id: ObjectId, event: Event) -> R<bool> {
    if !live(cx.s(), id) || crate::static_rules::cant_transform(cx, cx.cards(), id) {
        return Ok(false);
    }
    let obj = cx.s().obj(id);
    // A merged permanent is no double-faced permanent, but transforming it turns each of its double-faced components that can
    // transform (CR 731.2i).
    if cx.s().merge_of(id).is_some() {
        if !obj.zone.is(ZoneKind::Battlefield) || obj.marks.face_down_as.is_some() || !crate::merge::turn_components(cx, id) {
            return Ok(false);
        }
    } else {
        if !obj.zone.is(ZoneKind::Battlefield)
            || obj.marks.face_down_as.is_some()
            || !obj.represented_double_faced(cx.cards().backs[obj.card.0 as usize].is_some())
            || instant_or_sorcery(cx.card(cx.cards().face(obj.card, !obj.transformed)))
        {
            return Ok(false);
        }
        cx.st().update_obj(id, |o| o.transformed = !o.transformed);
        // A double-faced permanent that transforms or converts has a new timestamp, and so do the effects of its static
        // abilities (CR 613.7g, 613.7a). A merged permanent is no double-faced permanent (CR 731.2i): turning its
        // components over gives it none.
        cx.st().give_new_timestamp(id);
    }
    note_statics(cx, id);
    // The face now up, or what a copy effect makes it (CR 707.2), and a merged permanent's other components' faces (CR
    // 702.140e, 731.2i), each asked as its own card's.
    let texts: Vec<(CardId, Option<Linked>)> = cx.cards().texts_linked(cx.s(), id).collect();
    for (face, by) in texts {
        if let Some(as_transforms) = cx.cards().get(face).as_transforms
            && !cx.lost_all_abilities(id)
        {
            let controller = cx.s().obj(id).controller;
            // Its own text as it is now, though an ability of the permanent's transforms it.
            let asker = Asker::rule(cx.cards(), cx.s(), id, controller, by, face, RuleList::AsTransforms, 0);
            cx.own_text(false, |cx| as_transforms(cx, &asker))?;
        }
    }
    cx.emit(event);
    Ok(true)
}

/// Creates an emblem (CR 114.2): an object in the command zone, owned by the player, that nothing moves. `subtype` is the
/// creature type its text says "chosen" (CR 607.2d), kept as a permanent keeps what it chose as it entered (`Choices`). `maker`
/// is the ability that makes it, where its text names that object (`Kept::Maker`). None for a player who has left the game,
/// who would own it (CR 800.4d).
pub fn create_emblem(cx: &mut Cx, def: CardId, player: PlayerId, subtype: Option<Subtype>, maker: Option<Linked>) -> Option<ObjectId> {
    // The emblem's abilities are the creating text's (CR 114.2, 612.4): words that text changed are changed in them. An
    // ability's text is as it was put on the stack (`Cx::own_text`, CR 113.7a).
    let words = match cx.cause() {
        Cause::Spell(source) | Cause::Ability { source, .. } => Query::words(&*cx, source),
        _ => Words::NONE,
    };
    emblem_with_words(cx, def, player, words, subtype, maker)
}

/// Puts an emblem a variant gives a player into the command zone before the game begins, as a Vanguard player's vanguard
/// card begins there (CR 902.3): no effect makes it, so its text is its own, as printed (`Setup::variant`).
pub(crate) fn begin_with_emblem(cx: &mut Cx, def: CardId, player: PlayerId) -> Option<ObjectId> {
    emblem_with_words(cx, def, player, Words::NONE, None, None)
}

/// The emblem `entering` gets its controller as it arrives as `permanent` (`Entering::emblem`, CR 614.12, 114.2): the creating
/// text is the permanent's own - the text it entered with, acquired as its own (CR 607.5, 707.9a), and its words - and
/// `permanent`, the new object it is by now, is the object it names (CR 400.7).
fn emblem_as_it_arrives(cx: &mut Cx, entering: &Entering, permanent: ObjectId) {
    let Some(def) = entering.emblem else { return };
    let maker = Linked { object: permanent, text: cx.cards().linked_card(entry_maker(cx, entering)), acquired: Acquired::OWN };
    let words = Query::words(&*cx, permanent);
    let player = cx.s().obj(permanent).controller;
    emblem_with_words(cx, def, player, words, None, Some(maker));
}

/// "When you do, ..." of the copy effect `entering` entered by (`CopyAlso::when_you_do`, CR 603.11, 603.12) triggers as it arrives as
/// `permanent`: only now has its controller had it enter as that copy - not where the entry was replaced (CR 614.6) or can't
/// happen - and only of the last copy effect applied to it (CR 707.9g).
fn copy_effects_trigger(cx: &mut Cx, entering: &Entering, permanent: ObjectId) {
    let Some(copied) = entering.copied else { return };
    let Some(ability) = copied.also.when_you_do else { return };
    let controller = cx.s().obj(permanent).controller;
    cx.reflexive(permanent, controller, ability, Target::Object(copied.original), None, &[]);
}

fn emblem_with_words(cx: &mut Cx, def: CardId, player: PlayerId, words: Words, subtype: Option<Subtype>, maker: Option<Linked>) -> Option<ObjectId> {
    // An object a player who has left the game would own isn't created (CR 800.4d).
    if !cx.s().in_game(player) {
        return None;
    }
    let copy = (!words.is_printed()).then(|| Copiable { words, ..Copiable::of(def) });
    let turn = cx.s().turn.number;
    let timestamp = cx.st().timestamp();
    let mut obj = Obj::new(def, player, Zone::COMMAND);
    obj.controlled_since = turn;
    obj.timestamp = timestamp;
    obj.copy = copy;
    if subtype.is_some() {
        obj.marks.choices = Choices::entered(cx.cards().linked_card(def), Entered { subtype, ..Entered::default() });
    }
    if let Some(by) = maker {
        // An emblem's first keeping: there is always room (`CHOSEN_KEPT`).
        obj.marks.choices.keep(by, Kept::Maker(by.object));
    }
    let id = cx.st().push_obj(obj);
    cx.st().zone_push(Zone::COMMAND, id);
    note_statics(cx, id);
    Some(id)
}

/// The copiable values of the tokens a creation makes (CR 707.2): one set for every token, or each token's own.
#[derive(Clone, Copy)]
enum Copies<'a> {
    All(Option<Copiable>),
    Each(&'a [Copiable]),
}

impl Copies<'_> {
    fn of(&self, token: usize) -> Option<Copiable> {
        match self {
            Copies::All(copy) => *copy,
            Copies::Each(each) => each.get(token).copied(),
        }
    }
}

/// Creates tokens that are copies of different permanents as one instruction (CR 707.2, 111.1, 603.6a): each is a copy of
/// its own copiable values, all enter together and what watches them sees one event (CR 603.2c), so each token sees the
/// others enter (the Face Yourself ruling). `copies` are the values and who controls the token.
pub fn create_token_copies_together(cx: &mut Cx, copies: &[(Copiable, PlayerId)]) -> R<Vec<ObjectId>> {
    create_token_copies_together_tapped(cx, copies, false)
}

/// `create_token_copies_together`, each token entering tapped when `tapped` (CR 110.5b, 614.1c): created tapped, not tapped
/// afterwards, so nothing sees one of them untapped. "Create a tapped token that's a copy of it" for each of several tokens.
pub fn create_token_copies_together_tapped(cx: &mut Cx, copies: &[(Copiable, PlayerId)], tapped: bool) -> R<Vec<ObjectId>> {
    let tokens: Vec<(CardId, PlayerId)> = copies.iter().map(|&(values, controller)| (values.card, controller)).collect();
    let values: Vec<Copiable> = copies.iter().map(|&(values, _)| values).collect();
    create_tokens_onto(cx, &tokens, tapped, Copies::Each(&values), &[], Words::NONE, None, &[], None)
}

/// `create_token_copies_together`, each token with the place in `copies` of the one it was created for: "for each opponent,
/// create a token ... that attacks that opponent" (encore, CR 702.141a) has each token attack its own opponent, however many a
/// replacement makes of it (CR 614.1a). A token made in place of a copy, or added because of it (Doubling Season's, Divine
/// Visitation's, Chatterfang's), was created for that place; one an effect adds to the whole event (Quina's Frog) for none
/// (`replace::token_batch`).
pub fn create_token_copies_for_each(cx: &mut Cx, copies: &[(Copiable, PlayerId)]) -> R<Vec<(ObjectId, Option<usize>)>> {
    let tokens: Vec<(CardId, PlayerId)> = copies.iter().map(|&(values, controller)| (values.card, controller)).collect();
    let values: Vec<Copiable> = copies.iter().map(|&(values, _)| values).collect();
    create_tokens_placed(cx, &tokens, false, Copies::Each(&values), &[], Words::NONE, None, &[], None)
}

/// One token for each of `entries`, created together as one instruction (CR 101.4, 111.1) and each entering attacking
/// what its own entry names (CR 508.4): "for each opponent, create a token ... attacking that player". They are one event,
/// so what watches tokens entering sees them together (CR 603.2c), and each is attacking as its entry is matched
/// (CR 603.6a); none was declared as an attacker (CR 506.3, 508.4), so nothing that triggers on attackers being declared
/// sees it. Each is `card` with the words of the text making it (CR 612.4: Adeline, Resplendent Cathar; Hero of Bladehold;
/// Stampede Surfer); `create_token_copies_attacking_each` makes copies. A replacement changes the one event (CR 614.1a), and
/// the tokens it makes are created with what the effect specifies, attacking included (the Chatterfang and Divine Visitation
/// rulings): a further token made for an entry (Doubling Season's) attacks what that entry allows
/// (`EntersAttacking::others`), and one the replacement adds of its own (Quina's Frog, Chatterfang's Squirrels) what its
/// controller chooses (`enter_attacking_each`).
pub fn create_tokens_attacking_each(cx: &mut Cx, card: CardId, controller: PlayerId, tapped: bool, entries: &[EntersAttacking]) -> R<Vec<ObjectId>> {
    if entries.is_empty() {
        return Ok(Vec::new());
    }
    let words = creating_words(cx, None);
    let tokens = vec![(card, controller); entries.len()];
    create_tokens_onto(cx, &tokens, tapped, Copies::All(None), &[], words, None, &[], Some(AttackEntry::Each(entries)))
}

/// `create_tokens_attacking_each` for token copies (CR 707.2), each of its own values: one token for each of `copies`, a copy
/// of its values entering attacking what its entry names, all created together as one instruction (CR 101.4, 603.2c).
/// Mardu Siegebreaker (a copy of each card it exiled for each opponent, CR 607.3), Shredder, Shadow Master and myriad.
pub fn create_token_copies_attacking_each(cx: &mut Cx, copies: &[(Copiable, EntersAttacking)], controller: PlayerId, tapped: bool) -> R<Vec<ObjectId>> {
    if copies.is_empty() {
        return Ok(Vec::new());
    }
    let tokens: Vec<(CardId, PlayerId)> = copies.iter().map(|(values, _)| (values.card, controller)).collect();
    let values: Vec<Copiable> = copies.iter().map(|&(values, _)| values).collect();
    let entries: Vec<EntersAttacking> = copies.iter().map(|(_, entry)| entry.clone()).collect();
    create_tokens_onto(cx, &tokens, tapped, Copies::Each(&values), &[], Words::NONE, None, &[], Some(AttackEntry::Each(&entries)))
}

/// One token for each of `copies`, a copy of its values (CR 707.2), all created together as one instruction (CR 101.4, 603.2c),
/// each entering blocking the attacker its entry names (CR 509.4, `combat_changes::enter_blocking`). A token a replacement
/// makes for an entry blocks the same creature, and one it adds for the whole event what its controller chooses.
pub fn create_token_copies_blocking(cx: &mut Cx, copies: &[(Copiable, ObjectId)], controller: PlayerId) -> R<Vec<ObjectId>> {
    if copies.is_empty() {
        return Ok(Vec::new());
    }
    let tokens: Vec<(CardId, PlayerId)> = copies.iter().map(|(values, _)| (values.card, controller)).collect();
    let (values, attackers): (Vec<Copiable>, Vec<ObjectId>) = copies.iter().copied().unzip();
    create_tokens_onto(cx, &tokens, false, Copies::Each(&values), &[], Words::NONE, None, &[], Some(AttackEntry::Blocking(&attackers)))
}

/// The words of the text creating tokens (CR 612.4, 612.2a): a token is what the text that makes it says, so a changed text
/// makes tokens of the colors and creature types it names now - an ability's text as it was put on the stack
/// (`Cx::own_text`, CR 113.7a). A copy is its copiable values, and takes none.
fn creating_words(cx: &Cx, copy: Option<Copiable>) -> Words {
    match cx.cause() {
        Cause::Spell(source) | Cause::Ability { source, .. } if copy.is_none() => Query::words(cx, source),
        _ => Words::NONE,
    }
}

/// Creates tokens that are copies of a permanent (CR 707.2, 111.1): the permanent's copiable values, its own copy
/// effect's exceptions included.
pub fn create_token_copies(cx: &mut Cx, values: Copiable, controller: PlayerId, count: u32) -> R<Vec<ObjectId>> {
    create_tokens_as(cx, values.card, controller, count, false, Some(values), &[])
}

/// `create_token_copies`, each token entering with these counters (CR 122.6, 614.1c): "create a token that's a copy of this
/// creature. The token enters with that many +1/+1 counters on it" (Ochre Jelly).
pub fn create_token_copies_with_counters(cx: &mut Cx, values: Copiable, controller: PlayerId, count: u32, with: &[(CounterKind, i32)]) -> R<Vec<ObjectId>> {
    create_tokens_as(cx, values.card, controller, count, false, Some(values), with)
}

/// `create_token_copies`, tapped as they enter when `tapped` (CR 110.5b, 614.1c): myriad's "token copy that's tapped and
/// attacking" (CR 702.116a) is created tapped, not tapped afterwards.
pub fn create_token_copies_tapped(cx: &mut Cx, values: Copiable, controller: PlayerId, count: u32, tapped: bool) -> R<Vec<ObjectId>> {
    create_tokens_as(cx, values.card, controller, count, tapped, Some(values), &[])
}

/// Thousand-Faced Shadow and Flamerush Rider make token copies entering tapped and attacking (CR 508.4, 707.2).
/// The explicit defender, or each token's controller's choice, is established before ETB matching (CR 603.6a).
pub fn create_token_copies_attacking(cx: &mut Cx, values: Copiable, controller: PlayerId, count: u32, tapped: bool, defender: Option<Target>) -> R<Vec<ObjectId>> {
    let tokens = vec![(values.card, controller); tokens_asked(count)];
    let attack = defender.map_or(AttackEntry::Choose, AttackEntry::Defender);
    create_tokens_onto(cx, &tokens, tapped, Copies::All(Some(values)), &[], Words::NONE, None, &[], Some(attack))
}

/// An object that ceases to exist where it is, in no zone it can be in (CR 111.7, 111.8, 707.10a, 704.5d, 800.4a), as it
/// last existed there (CR 608.2h).
pub fn cease_to_exist(cx: &mut Cx, zone: Zone, id: ObjectId) {
    cease_together(cx, &[(zone, id)]);
}

/// Objects that cease to exist at once (CR 800.4a: a leaving player's; CR 704.3: tokens and copies the state-based actions
/// end together): each one's last-known information is taken before any of them is gone, so none misses the effects of
/// another (a Glorious Anthem leaving with the creatures it pumped).
pub fn cease_together(cx: &mut Cx, objects: &[(Zone, ObjectId)]) {
    cease_together_as(cx, objects, None);
}

/// `cease_together`, each object as it was `then`, where that was taken: just before the loss its owner leaves the game
/// with (CR 800.4i, 704.3), not as the loss, and what else the check that made it did, have left it. What was attached to it, what
/// it was attached to, what goaded it and what it was in combat with may all have gone in that check: they left together.
fn cease_together_as(cx: &mut Cx, objects: &[(Zone, ObjectId)], then: Option<&crate::settle::Leaving>) {
    // An object that has come to be since then (a card on top of a library, no longer revealed, CR 401.6) is as it is now.
    let since: Vec<(Zone, ObjectId)> = objects.iter().copied().filter(|&(_, id)| then.is_none_or(|then| then.row(id).is_none())).collect();
    let since = crate::settle::Leaving::now(cx, &since);
    for &(zone, id) in objects {
        let row = *then.and_then(|then| then.row(id)).or_else(|| since.row(id)).expect("each was taken then or now");
        let row = cx.st().last_known_push(row);
        cx.st().zone_remove(zone, id);
        cx.st().update_obj(id, |o| {
            o.zone = Zone::GONE;
            o.last_known = Some(row);
        });
    }
    for &effect in then.iter().flat_map(|then| &then.statics).chain(&since.statics) { cx.st().effect_push(effect); }
}

/// Copies of cards and of spells that would go from the stack to another zone - countered, returned, resolved with no permanent
/// to become - cease to exist there (CR 707.10a) and go nowhere. One that is face down is revealed to all players by its owner
/// as it leaves (CR 708.9), as a card's is (`move_together`): every seat may look at it from then on, though it has ceased
/// to exist (`visibility::knows_face`), as one whose owner left the game (`leave_game`).
pub fn copies_leave_the_stack(cx: &mut Cx, copies: &[ObjectId]) {
    let face_down: Vec<(PlayerId, ObjectId)> = copies.iter().filter(|&&id| cx.s().obj(id).face_down).map(|&id| (cx.s().obj(id).owner, id)).collect();
    reveal_before_ceasing(cx, face_down);
    let copies: Vec<(Zone, ObjectId)> = copies.iter().map(|&id| (Zone::STACK, id)).collect();
    cease_together(cx, &copies);
}

/// Face-down objects about to cease to exist are revealed to all players, each by the player with it (CR 708.9).
fn reveal_before_ceasing(cx: &mut Cx, revealed: Vec<(PlayerId, ObjectId)>) {
    if revealed.is_empty() {
        return;
    }
    let everyone = cx.s().seats().fold(0u8, |mask, p| mask | 1 << p.0);
    for &(_, card) in &revealed {
        cx.st().update_obj(card, |o| o.seen_by = everyone);
    }
    let events: Vec<Event> = revealed.into_iter().map(|(player, card)| Event::Revealed { player, card }).collect();
    cx.emit_batch(&events, None);
}

/// `id` as it is now, for last-known information once it has ceased to be this object (CR 400.7, 608.2h, 113.7a): it
/// changed zones, whatever zone it left, or ceased to exist. Its characteristics and words (CR 612) are what an ability of
/// it, or a delayed ability it created, reads after (High Tide whose "Island" Magical Hack made "Swamp" watches Swamps;
/// CR 603.7d). Nothing hidden reaches a player through it: it is read only where the rules read the object itself.
pub fn last_known_of(cx: &mut Cx, id: ObjectId) -> LastKnown {
    let chars = layers::source_chars(cx.cards(), cx.s(), &cx.g.log, id);
    last_known_from(cx, id, &chars)
}

/// Capture the attachment relationship before a simultaneous departure or phasing (CR 303.4b, 608.2h).
/// Only actual battlefield exits pay for this scan; entries, attacks, and damage snapshots do not.
pub(crate) fn departure_known_of(cx: &mut Cx, id: ObjectId) -> LastKnown {
    let chars = layers::source_chars(cx.cards(), cx.s(), &cx.g.log, id);
    departure_known_from(cx, id, &chars)
}

/// `departure_known_of` with `id`'s characteristics `chars` already worked out.
fn departure_known_from(cx: &mut Cx, id: ObjectId, chars: &Chars) -> LastKnown {
    let enchanted = cx.battlefield_source_is_enchanted(id);
    let modified = Query::is_modified(cx, id);
    let mut row = last_known_from(cx, id, chars);
    row.enchanted = enchanted;
    row.attached = Query::attached_to(cx, id).is_some();
    row.modified = modified;
    row.suspected = Query::is_suspected(cx, id);
    row.goaded = !Query::goaders(cx, id).is_empty();
    row.cant_be_enchanted = Query::enchanting_forbidden(cx, id, ObjectId::NONE, true);
    row.producible = crate::mana::yields::producible_as_it_leaves(cx, id);
    row
}

/// The history's record of `permanent` as it entered (CR 603.6a, 614.12), asked once every permanent entering with it is
/// there: its controller and characteristics then, kept in a last-known row (`Event::Entered::known`) so
/// `history::Entered::chars` says them however it changes after, as an attack's row does for the attacker.
pub(crate) fn entered_event(cx: &mut Cx, permanent: ObjectId) -> Event {
    let chars = cx.chars(permanent);
    let row = last_known_from(cx, permanent, &chars);
    let (controller, types) = (row.controller, row.types);
    let known = cx.st().last_known_push(row);
    Event::Entered { permanent, controller, types, known }
}

/// `last_known_of` with `id`'s characteristics `c` already worked out.
pub fn last_known_from(cx: &mut Cx, id: ObjectId, c: &Chars) -> LastKnown {
    // Every leaving object's row is prepared before the simultaneous move erases any pairs (CR 603.10a).
    // The member arena is journalled and cloned with the position, unlike a pointer into the undo journal.
    let known = cx.s().last_known(id).or_else(|| cx.s().phased_last_known(id))
        .map(|last| (last.blocked_creatures, last.blocking_creatures, last.banded_creatures));
    let (blocked_creatures, blocking_creatures, banded_creatures) = if let Some(known) = known {
        // A departed source can deal damage later (CR 113.7a). Its event snapshot must retain the same source LKI.
        known
    } else {
        // Normal casting and noncombat events pay no arena writes or allocations.
        let (blocked, blocking) = if cx.s().blocks.is_empty() {
            (Default::default(), Default::default())
        } else {
            let blocked: Vec<_> = cx.s().blocks.iter().filter(|b| b.blocker == id).map(|b| b.attacker).collect();
            let blocking: Vec<_> = cx.s().blocks.iter().filter(|b| b.attacker == id).map(|b| b.blocker).collect();
            (cx.st().members_push(&blocked), cx.st().members_push(&blocking))
        };
        let band = cx.s().attackers.iter().find(|a| a.id == id).map_or(0, |a| a.band);
        let banded = if band == 0 {
            Default::default()
        } else {
            let mates: Vec<_> = cx.s().attackers.iter().filter(|a| a.band == band && a.id != id).map(|a| a.id).collect();
            cx.st().members_push(&mates)
        };
        (blocked, blocking, banded)
    };
    let attacker = cx.s().attackers.iter().find(|a| a.id == id).map(|a| a.target);
    LastKnown {
        id,
        commander_ids: crate::merge::commander_ids(cx.s(), id),
        card: c.card,
        text: c.text,
        controller: cx.controller(id),
        token: cx.s().obj(id).token,
        name: c.name,
        name_and_cost: c.name_and_cost,
        supertypes: c.supertypes,
        types: c.types,
        subtypes: c.subtypes,
        colors: c.colors,
        power: c.power,
        toughness: c.toughness,
        base_power: c.base_power,
        base_toughness: c.base_toughness,
        keywords: c.keywords,
        toxic: c.toxic,
        // Every quality, whichever Auras an instance spares (`Chars::as_known`).
        protection: c.protection_colors(),
        protection_color_counts: c.protection_color_counts,
        protection_players: c.protection_players,
        protection_types: c.protection_card_types(),
        protection_rare: c.protection_rare,
        protection_name: c.protection_name,
        spell: c.spell,
        protection_colored_spells: c.protection_colored_spells,
        protection_spell_types: c.protection_spell_types,
        protection_snow: c.protection_snow,
        corrupted: c.corrupted,
        protection_corrupted: c.protection_corrupted,
        ring_bearer: c.ring_bearer,
        protection_ring_bearers: c.protection_ring_bearers,
        protection_spells: c.protection_spells,
        protection_cast_this_turn: c.protection_cast_this_turn,
        protection_everything: c.protection_everything,
        hexproof_from: c.hexproof_from,
        must_attack: c.must_attack,
        attacking: attacker.is_some(),
        attacked: attacker.unwrap_or(Target::None),
        enchanted: cx.s().last_known(id).or_else(|| cx.s().phased_last_known(id)).is_some_and(|last| last.enchanted),
        attached: cx.s().last_known(id).or_else(|| cx.s().phased_last_known(id)).is_some_and(|last| last.attached),
        modified: cx.s().last_known(id).or_else(|| cx.s().phased_last_known(id)).is_some_and(|last| last.modified),
        suspected: cx.s().last_known(id).or_else(|| cx.s().phased_last_known(id)).is_some_and(|last| last.suspected),
        goaded: cx.s().last_known(id).or_else(|| cx.s().phased_last_known(id)).is_some_and(|last| last.goaded),
        cant_be_enchanted: cx.s().last_known(id).or_else(|| cx.s().phased_last_known(id)).is_some_and(|last| last.cant_be_enchanted),
        producible: cx.s().last_known(id).or_else(|| cx.s().phased_last_known(id)).and_then(|last| last.producible),
        blocking: cx.s().blockers.contains(&id),
        alone_in_combat: attacker.is_some() && cx.s().attackers.len() == 1 || cx.s().blockers.contains(&id) && cx.s().blockers.len() == 1,
        blocked_creatures,
        blocking_creatures,
        banded_creatures,
        mana_value: cantrip_api::mana_value_of(&|card| cx.cards().get(card), cx.s(), id, c),
        abilities: c.abilities,
        words: cantrip_api::words(cx.cards(), cx.s(), id),
        madness: crate::static_rules::has_madness(cx, cx.cards(), id),
    }
}

/// The effects of spells and abilities that change a permanent spell's characteristics or controller go on applying to the
/// permanent it becomes (CR 400.7a), moved onto it as it arrives (`arrive`, a card's spell) or is made (`token_entries`, a
/// copy's token): a spell whose text was changed is a permanent with that text, and a creature spell cast
/// with suspend that gained haste is a creature with haste (CR 702.62a). Each is an effect of a layer (`layers::effect_layer`)
/// or a change of control; it keeps its timestamp and duration. So does a replacement effect made about the spell for the
/// permanent it becomes (`GrantedReplacementDef::becomes`, CR 608.3: Illusionary Mask's).
pub fn carry_effects(cx: &mut Cx, spell: ObjectId, permanent: ObjectId) {
    if cx.s().effects.is_empty() {
        return;
    }
    let cards = cx.cards();
    let goes_on = |e: &cantrip_state::ContinuousEffect| e.affected == spell && carries(cards, e.kind);
    let carried: Vec<cantrip_state::ContinuousEffect> = cx.s().effects.iter().filter(|e| goes_on(e)).copied().collect();
    if carried.is_empty() {
        return;
    }
    let keep: Vec<bool> = cx.s().effects.iter().map(|e| !goes_on(e)).collect();
    let effects_before = cx.s().effects.len();
    cx.st().effects_keep(&keep);
    // An effect that ends changes the game with no event (CR 603.8).
    if cx.s().effects.len() < effects_before {
        cx.state_changed();
    }
    for e in carried {
        cx.st().effect_push(cantrip_state::ContinuousEffect { affected: permanent, ..e });
    }
}

/// Whether an effect of `kind` on a permanent spell goes on to the permanent it becomes (`carry_effects`).
fn carries(cards: &CardTable, kind: EffectKind) -> bool {
    changes_spell_for_permanent(kind)
        || matches!(kind, EffectKind::Replacement { card, index, .. } if cards.get(card).granted_replacements[index as usize].becomes)
}

/// Whether an effect of `kind` that a resolved spell or ability put on a permanent spell goes on applying to the permanent
/// that spell becomes (CR 400.7a: one that changes its characteristics - an effect of a layer, `layers::effect_layer` - or
/// its controller): what that permanent has once it is there (`carry_effects`) and what it is judged with as it enters
/// (CR 614.12, `as_it_would_exist`).
fn changes_spell_for_permanent(kind: EffectKind) -> bool {
    layers::effect_layer(kind).is_some() || matches!(kind, EffectKind::Control(_))
}

/// Whether `entering` is a permanent spell that a resolved spell or ability changed on the stack in a way the permanent it
/// becomes keeps (CR 400.7a, `changes_spell_for_permanent`) and `of` says - so that, as it enters, it is not what its card or
/// copy effect alone would make it (CR 614.12; whose effects those are: `cantrip_api::enters_as_spell`). Asked only where an
/// answer depends on it, and nearly every entry has none: with no effect in the game at all it is answered at once, and
/// otherwise only an effect on it is looked at, and whose it is only where there is one.
fn spell_changed(cx: &Cx, entering: &Entering, of: impl Fn(EffectKind) -> bool) -> bool {
    let id = entering.object;
    let effects = &cx.s().effects;
    !effects.is_empty()
        && effects.iter().any(|e| e.affected == id && changes_spell_for_permanent(e.kind) && of(e.kind))
        && cantrip_api::enters_as_spell(cx.s(), id)
}

/// The most tokens a creation makes a player control, phased-out ones among them: a limit the repository owner allowed
/// (`docs/rules-exceptions.md`, RX-11), not a rule. Doublers of token doublers - Extravagant Replication copying Doubling
/// Season each upkeep - ask for 2^2059 tokens in four upkeeps, which no machine holds; and the engine's cost of each entry,
/// and what the client can draw, grow with the permanents there (KI-180). A creation makes tokens for a player only while
/// they control fewer than this (`token_room`), and the game goes on. Per player, so that one player at the limit never
/// stops another's tokens being made. A token that comes under a player's control otherwise (a control-changing effect) is
/// never refused or removed: the limit is on creating. One constant: the owner's figure was "255 or 512", and 512 keeps a
/// player's count of creatures, targets and the like past 255 - where a narrow type would wrap - reachable and tested.
pub const MOST_TOKENS_A_PLAYER_CONTROLS: usize = 512;

/// How many more tokens a creation can make for `player`: the room left under `MOST_TOKENS_A_PLAYER_CONTROLS` by the tokens
/// they control, on the battlefield or phased out, none once they are at it (or past it, by taking control of others).
/// Nontoken permanents are bounded by decks and by hand play: not counted, nor limited. The token a copy of a permanent
/// spell becomes is not created (CR 111.13), so it is not limited, but once there it counts as any token does. The one
/// place the rule of the limit is decided.
pub(crate) fn token_room(s: &GameState, player: PlayerId) -> usize {
    let theirs = s.battlefield().iter().chain(s.zone(Zone::PHASED_OUT)).filter(|&&id| s.obj(id).token && s.obj(id).controller == player).count();
    MOST_TOKENS_A_PLAYER_CONTROLS.saturating_sub(theirs)
}

/// A count of tokens asked for, as the length of the list that asks for them: held at `MOST_TOKENS_A_PLAYER_CONTROLS` before
/// the list is made, since no creation makes a player more than that (RX-11).
pub(crate) fn tokens_asked(count: u32) -> usize {
    (count as usize).min(MOST_TOKENS_A_PLAYER_CONTROLS)
}

/// The room `player` has left in a creation under way: their `token_room` as it is first asked, kept in `rooms`.
fn room_left<'a>(s: &GameState, rooms: &'a mut Vec<(PlayerId, usize)>, player: PlayerId) -> &'a mut usize {
    let at = match rooms.iter().position(|&(p, _)| p == player) {
        Some(at) => at,
        None => {
            rooms.push((player, token_room(s, player)));
            rooms.len() - 1
        }
    };
    &mut rooms[at].1
}

/// Creates tokens (CR 111.2): each a new object on the battlefield, from no zone.
pub fn create_tokens(cx: &mut Cx, card: CardId, controller: PlayerId, count: u32, tapped: bool) -> R<Vec<ObjectId>> {
    create_tokens_as(cx, card, controller, count, tapped, None, &[])
}

fn create_tokens_as(
    cx: &mut Cx,
    card: CardId,
    controller: PlayerId,
    count: u32,
    tapped: bool,
    copy: Option<Copiable>,
    with: &[(CounterKind, i32)],
) -> R<Vec<ObjectId>> {
    let tokens = vec![(card, controller); tokens_asked(count)];
    create_tokens_batch(cx, &tokens, tapped, copy, with)
}

/// The card, copy values and face up of a token made with `card` and `copy` (CR 707.8a), or of a copy of a double-faced spell
/// (CR 707.10g). A copy of a double-faced permanent, card or spell (`Copiable::faces`) is double-faced, its card
/// that front face, with the face up that was: copying its own faces, its copy values are kept only for their exceptions,
/// which apply to either face (`Obj::own_faces`); copying what a copy effect over it made it (`Copiable::is_over_both_faces`:
/// Glasspool Mimic as a copy of a creature, a Delver of Secrets as a copy of another), they are that copy effect, over both
/// faces, as on the card. A copy of one face of a double-faced card - a copy of a Clone that copied
/// one - is single-faced (`TokenFaces::One`). Any other copy, that of a meld card or a melded permanent included (CR 707.8,
/// 713.1), is of the card its values name, kept only for its exceptions. The token's card, its copy values, whether it enters
/// back face up, and whether it is single-faced where its card is not.
fn token_faces(cards: &CardTable, card: CardId, copy: Option<Copiable>) -> (CardId, Option<Copiable>, bool, TokenFaces) {
    let Some(c) = copy else { return (card, None, false, TokenFaces::Card) };
    match c.faces() {
        Some(front) if c.is_over_both_faces() => (front, Some(c.from_faces(None, false)), c.back_up(), TokenFaces::Card),
        Some(front) => {
            debug_assert!(c.card == cards.face(front, c.back_up()), "a double-faced object's own values are those of its face that is up");
            let own = Copiable { card: front, ..c }.own_faces_of(front);
            (front, own.has_exceptions().then_some(own), c.back_up(), TokenFaces::Card)
        }
        None => {
            let c = c.from_faces(None, false);
            let faces = if cards.get(c.card).double_faced() { TokenFaces::One } else { TokenFaces::Card };
            (c.card, c.has_exceptions().then_some(c), false, faces)
        }
    }
}

/// Token copy values, including text changes in the creating instruction (CR 612.4, 707.2): the colors and subtypes the
/// changed text names, and the name of a token named for its subtypes (CR 111.4, 612.2a).
fn token_copy(cards: &CardTable, card: CardId, copy: Option<Copiable>, words: Words) -> Option<Copiable> {
    if words.is_printed() {
        return copy;
    }
    cantrip_api::token_values(cards.get(card), card, words)
}

/// Whether an instruction names a defender, one for each token, or leaves its choice to the entering creature's controller
/// (CR 508.4), or has each token enter blocking an attacker it names (CR 509.4).
#[derive(Clone, Copy)]
enum AttackEntry<'a> {
    Defender(Target),
    /// The token asked for at each position attacks what its entry names ("for each opponent, create a token ... attacking
    /// that player").
    Each(&'a [EntersAttacking]),
    /// The token asked for at each position enters blocking the attacker at that position.
    Blocking(&'a [ObjectId]),
    Choose,
}

/// Creates tokens of several definitions as one instruction (CR 111.1, 101.4): all enter at once, and what watches
/// them sees one event (CR 603.2c).
pub fn create_tokens_batch(cx: &mut Cx, tokens: &[(CardId, PlayerId)], tapped: bool, copy: Option<Copiable>, with: &[(CounterKind, i32)]) -> R<Vec<ObjectId>> {
    create_tokens_batch_attacking(cx, tokens, tapped, copy, with, None)
}

fn create_tokens_batch_attacking(cx: &mut Cx, tokens: &[(CardId, PlayerId)], tapped: bool, copy: Option<Copiable>, with: &[(CounterKind, i32)], attacking: Option<Target>) -> R<Vec<ObjectId>> {
    let words = creating_words(cx, copy);
    create_tokens_worded(cx, tokens, tapped, copy, with, words, None, attacking)
}

/// Creates tokens whose text has `words` (CR 612.4): `create_tokens_batch` with the words given, not the creating text's.
/// `spell` is the copy of a permanent spell, as it resolves, the token is the permanent of (CR 707.10f), if it is: such a token is not
/// created (CR 111.13) but enters from the stack as the spell resolves, so its `ZoneChange` is `old: spell, from: Stack,
/// reason: Resolve`, as any permanent spell's is, and the spell `became` the token as the token is made, before its entry is
/// worked out (and became nothing if the token does not arrive), so "if you cast it" (CR 707.12, 614.1c, 603.4) finds the copy's
/// cast from either.
/// An Aura spell's token enters attached to what the spell targeted, wherever that is (CR 303.4f, 608.3b, 707.10c): a
/// creature card in a graveyard for Animate Dead (CR 303.4a), as the Aura card itself would.
#[allow(clippy::too_many_arguments)]
pub fn create_tokens_worded(
    cx: &mut Cx,
    tokens: &[(CardId, PlayerId)],
    tapped: bool,
    copy: Option<Copiable>,
    with: &[(CounterKind, i32)],
    words: Words,
    spell: Option<&StackItem>,
    attacking: Option<Target>,
) -> R<Vec<ObjectId>> {
    create_tokens_onto(cx, tokens, tapped, Copies::All(copy), with, words, spell, &[], attacking.map(AttackEntry::Defender))
}

/// Creates tokens, each "attached to" its own permanent or player, as one instruction (CR 111.1, 303.4, 101.4):
/// `Game::create_tokens_attached`, with the words of the text making them (CR 612.4). All enter at once and what watches
/// tokens entering sees one event (CR 603.2c).
pub fn create_tokens_attached(cx: &mut Cx, tokens: &[(CardId, PlayerId, Target)]) -> R<Vec<ObjectId>> {
    let words = match cx.cause() {
        Cause::Spell(source) | Cause::Ability { source, .. } => Query::words(&*cx, source),
        _ => Words::NONE,
    };
    let made: Vec<(CardId, PlayerId)> = tokens.iter().map(|&(card, controller, _)| (card, controller)).collect();
    let hosts: Vec<Target> = tokens.iter().map(|&(_, _, host)| host).collect();
    create_tokens_onto(cx, &made, false, Copies::All(None), &[], words, None, &hosts, None)
}

/// `create_tokens_attached` for token copies (CR 707.2), each of its own values: "for each ... attached to it, create a token
/// that's a copy of that permanent attached to that creature" (Arna Kennerüd, Skycaptain; Three Dog, Galaxy News DJ).
pub fn create_token_copies_attached(cx: &mut Cx, copies: &[(Copiable, PlayerId, ObjectId)]) -> R<Vec<ObjectId>> {
    let made: Vec<(CardId, PlayerId)> = copies.iter().map(|&(values, controller, _)| (values.card, controller)).collect();
    let values: Vec<Copiable> = copies.iter().map(|&(values, ..)| values).collect();
    let hosts: Vec<Target> = copies.iter().map(|&(.., host)| Target::Object(host)).collect();
    create_tokens_onto(cx, &made, false, Copies::Each(&values), &[], Words::NONE, None, &hosts, None)
}

/// `create_tokens_worded`, each token an effect says is created attached to a host entering so (CR 303.4): `hosts` are
/// the hosts of the tokens asked for, by place in `tokens` (none when empty), and each token made enters attached to the
/// host of the token asked for that it is one of "those tokens" for, or that an effect added it for (`replace::token_batch`;
/// a token an effect added for the whole event has none). An Aura only if it could legally enchant its host as it enters, and not created otherwise
/// (CR 303.4i); an Equipment if it could equip it, and unattached otherwise (CR 301.5e); a Fortification follows the
/// same rule for a land (CR 301.6); anything else enters unattached (CR 303.4h). A player is a host for an Aura that could enchant
/// them, and for nothing else. The choice is the effect's, not a target
/// (hexproof does not matter).
#[allow(clippy::too_many_arguments)]
fn create_tokens_onto(
    cx: &mut Cx,
    tokens: &[(CardId, PlayerId)],
    tapped: bool,
    copies: Copies,
    with: &[(CounterKind, i32)],
    words: Words,
    spell: Option<&StackItem>,
    hosts: &[Target],
    defender: Option<AttackEntry<'_>>,
) -> R<Vec<ObjectId>> {
    let created = create_tokens_placed(cx, tokens, tapped, copies, with, words, spell, hosts, defender)?;
    Ok(created.into_iter().map(|(token, _)| token).collect())
}

/// `create_tokens_onto`, each token created with the place in `tokens` of the one asked for that it stands for, if any.
#[allow(clippy::too_many_arguments)]
fn create_tokens_placed(
    cx: &mut Cx,
    tokens: &[(CardId, PlayerId)],
    tapped: bool,
    copies: Copies,
    with: &[(CounterKind, i32)],
    words: Words,
    spell: Option<&StackItem>,
    hosts: &[Target],
    defender: Option<AttackEntry<'_>>,
) -> R<Vec<(ObjectId, Option<usize>)>> {
    replace::event(cx, |cx| {
        let created = cx.one_event(|cx| create_tokens_entering(cx, tokens, tapped, copies, with, words, spell, hosts, defender));
        if created.is_err() {
            replace::event_stopped(cx);
        }
        created
    })
}

#[allow(clippy::too_many_arguments)]
fn create_tokens_entering(
    cx: &mut Cx,
    tokens: &[(CardId, PlayerId)],
    tapped: bool,
    copies: Copies,
    with: &[(CounterKind, i32)],
    words: Words,
    spell: Option<&StackItem>,
    hosts: &[Target],
    defender: Option<AttackEntry<'_>>,
) -> R<Vec<(ObjectId, Option<usize>)>> {
    // No token is created under the control of a player who has left the game (CR 800.4b), who would own it too (CR 111.2,
    // 800.4d): there is no creation of theirs for anything to replace. `asked` is the place of each token that is left.
    let asked: Vec<usize> = (0..tokens.len()).filter(|&i| cx.s().in_game(tokens[i].1)).collect();
    if asked.is_empty() {
        return Ok(Vec::new());
    }
    // Replacements inspect copy exceptions and changed text too (CR 614.12).
    let proposed: Vec<(CardId, Option<Copiable>, PlayerId)> =
        asked.iter().map(|&i| (tokens[i].0, token_copy(cx.cards(), tokens[i].0, copies.of(i), words), tokens[i].1)).collect();
    // CR 614.1a: how many of each there are is decided by what would replace the creation, before any of them is made. The
    // token a copy of a permanent spell becomes as it resolves is not created (CR 111.13, 707.10f), so nothing replaces it.
    let replaced = if spell.is_some() { None } else { replace::token_batch(cx, &proposed) };
    let as_asked: Vec<NewToken> = if replaced.is_some() { Vec::new() } else { proposed.iter().map(NewToken::asked).collect() };
    let tokens = replaced.as_ref().map_or(&as_asked[..], |(tokens, _)| &tokens[..]);
    // Which token asked for each one made is one of "those tokens" for, if any (`replace::token_batch`).
    let stands_for = |place: usize| replaced.as_ref().map_or(Some(place), |(_, stands)| stands[place]).map(|place| asked[place]);
    let before: Vec<ObjectId> = cx.s().battlefield().to_vec();
    // Every question of it is answered before any of it happens, as a move's is (`move_together_entering_moves`).
    let mut arriving = cx.working_out(|cx| -> R<Vec<TokenEntry>> {
        let mut arriving = token_entries(cx, tokens, tapped, with, spell, hosts, &stands_for)?;
        // The order of the timestamps they receive at once (CR 613.7m), the last of those questions.
        let receiving: Vec<Receiving> = arriving.iter().map(|token| Receiving::entering(cx, &token.entering)).collect();
        for (rank, place) in timestamp_order::chosen(cx, &receiving)?.into_iter().enumerate() {
            arriving[place].rank = rank;
        }
        Ok(arriving)
    })?;
    cx.event_happens();
    // A player who conceded at a question a later token's entry asked (CR 104.3a) has left the game before any of them enters.
    arriving.retain(|token| token.can_still_enter(cx));
    // The copy of a permanent spell becomes one token (CR 707.10f, 608.3f), linked as it was made (above), so that its entry,
    // and what triggers on it, finds the spell it was and the spell's cast ("if you cast it", CR 707.12, 603.4). A token that
    // did not arrive - not a permanent after all, kept out, an Aura with nothing to enchant, sent elsewhere instead - never
    // existed (CR 111.7, 303.4g), and the spell became nothing.
    if let Some(spell) = spell
        && arriving.is_empty()
    {
        cx.st().update_obj(spell.object, |o| o.became = None);
    }
    let mut events = Vec::new();
    let created = tokens_enter(cx, &arriving, spell, defender, &mut events);
    // Tokens entering trigger no look-back ability (CR 603.10a).
    let then = crate::settle::Then::none();
    cx.emit_batch(&events, Some(crate::settle::Before { battlefield: &before, then: &then, seen_by_all: &[] }));
    Ok(created.into_iter().zip(arriving.iter().map(|token| token.asked)).collect())
}

/// The tokens `arriving`, worked out, enter the battlefield together (CR 111.1), with what is to be announced of it added to
/// `events`: they are all there, and attacking where they enter so, before anything is said of them.
fn tokens_enter(
    cx: &mut Cx,
    arriving: &[TokenEntry],
    spell: Option<&StackItem>,
    defender: Option<AttackEntry<'_>>,
    events: &mut Vec<Event>,
) -> Vec<ObjectId> {
    let mut created = Vec::with_capacity(arriving.len());
    let mut told = Vec::new();
    let stamps = timestamps(cx, &arriving.iter().map(|token| (token.rank, 1)).collect::<Vec<_>>());
    for (token, stamp) in arriving.iter().zip(stamps) {
        let id = arrive(cx, &token.entering, Arrival::Made, stamp, &mut told);
        let (old, from, reason) = match spell {
            Some(spell) => (spell.object, Zone::STACK, ZoneReason::Resolve),
            None => (id, Zone::GONE, ZoneReason::Created),
        };
        events.push(Event::ZoneChange { old, new: id, from, to: Zone::BATTLEFIELD, part: false, reason, put_by: token.put_by, enchanted_left: None, from_revealed_hand: false, to_revealed_hand: false, shuffled_in: false, arranged: false, arranged_first: false, sent_by: ObjectId::NONE });
        events.append(&mut told);
        created.push(id);
    }
    // A replacement that has it arrive attacking (CR 614.1c, 508.4): in the combat as it arrives, as a permanent put there
    // by a move is (`move_together`).
    // An instruction and a replacement can both say attacking. Each arrival
    // chooses only once; an instruction that names a defender needs no choice.
    match defender {
        Some(AttackEntry::Defender(defender)) => enter_attacking(cx, &created, defender),
        Some(AttackEntry::Each(entries)) => {
            let places: Vec<Option<usize>> = arriving.iter().map(|token| token.asked).collect();
            enter_attacking_each(cx, &created, &places, entries);
        }
        Some(AttackEntry::Blocking(attackers)) => {
            let entered: Vec<(ObjectId, Option<ObjectId>)> =
                created.iter().zip(arriving).map(|(&id, token)| (id, token.asked.map(|place| attackers[place]))).collect();
            crate::combat_changes::enter_blocking(cx, &entered, events);
        }
        Some(AttackEntry::Choose) => enter_attacking_by_choice(cx, &created),
        None if arriving.iter().any(|token| token.attacking) => {
            let attacking: Vec<ObjectId> = arriving.iter().filter(|token| token.attacking).map(|token| token.entering.object).collect();
            enter_attacking_by_choice(cx, &attacking);
        }
        None => {}
    }
    // What entered attached to a permanent became attached to it (CR 301.5e, 303.4f).
    as_attached_together(cx, created.iter().copied());
    // Record the resolving ability's linked identity only for actual token creations. Unlike the general event cause,
    // this retains acquisition and the specific creating ability (CR 607.2c, 607.5).
    if spell.is_none() {
        if let Some(item) = cx.instructing().copied().filter(|item| item.kind != StackKind::Spell) {
            let by = Query::linked(cx, &item);
            for &token in &created {
                events.push(Event::TokenCreatedByAbility { token, by, ability: item.ability });
            }
        }
    }
    // What each token was as it entered (CR 603.6a, 614.12): judged once they are all there, as the permanents that enter by
    // a move are, so the history says it of tokens too.
    for &permanent in &created {
        events.push(entered_event(cx, permanent));
    }
    created
}

/// A token about to enter, worked out before any of those created with it does (CR 614.12, 101.4).
struct TokenEntry {
    /// How it enters, as the replacements left its entry.
    entering: Entering,
    put_by: Option<PlayerId>,
    /// A replacement has it arrive attacking (CR 614.1c, 508.4).
    attacking: bool,
    /// The token asked for that it is one of "those tokens" for, once a replacement has changed the creation.
    asked: Option<usize>,
    /// Its place among them in the order of the timestamps they receive (CR 613.7m).
    rank: usize,
}

impl TokenEntry {
    /// No token is created under the control of a player who has left the game (CR 800.4b), nor one such a player would own
    /// (CR 800.4d).
    fn can_still_enter(&self, cx: &Cx) -> bool {
        cx.s().in_game(self.entering.controller) && cx.s().in_game(cx.s().obj(self.entering.object).owner)
    }
}

/// The tokens that will enter of those `create_tokens_entering` makes, each with its entry worked out.
fn token_entries(
    cx: &mut Cx,
    tokens: &[NewToken],
    tapped: bool,
    with: &[(CounterKind, i32)],
    spell: Option<&StackItem>,
    hosts: &[Target],
    stands_for: &dyn Fn(usize) -> Option<usize>,
) -> R<Vec<TokenEntry>> {
    let outer_devouring = devours_begin(cx, tokens.len() > 1);
    let arriving = each_token_entry(cx, tokens, tapped, with, spell, hosts, stands_for);
    devours_end(cx, outer_devouring, arriving.is_ok());
    arriving
}

fn each_token_entry(
    cx: &mut Cx,
    tokens: &[NewToken],
    tapped: bool,
    with: &[(CounterKind, i32)],
    spell: Option<&StackItem>,
    hosts: &[Target],
    stands_for: &dyn Fn(usize) -> Option<usize>,
) -> R<Vec<TokenEntry>> {
    // CR 614.12, 101.4: tokens created together enter together. Each one's entering choices and replacements are worked
    // out before any of them is on the battlefield, so none sees another (Giada counts the Angels already there).
    let mut arriving: Vec<TokenEntry> = Vec::with_capacity(tokens.len());
    // A copy of a card cast face down (CR 707.12, 702.37c, 702.168b) is a face-down spell, and the permanent it becomes a
    // face-down one (CR 708.4, 707.10f) with the face-down values the spell has, over the copiable values it is turned face up as
    // (CR 708.8) - a token as a card's spell is (`arrive`). A copy of a face-down spell (CR 707.10) is face up, those
    // values its own (`copy_spell_as`), and so is its token.
    let face_down = spell.and_then(|spell| cx.s().obj(spell.object).face_down_values());
    // A creation makes each player no more tokens than they have room for (`token_room`, RX-11): the first of theirs that
    // enter, in the order asked for and then added, and none once they are at the limit; the game goes on. Each player's
    // room is judged by their own tokens, as it is first needed, and only a token that enters uses it up: one that is not
    // created (below) leaves its place to the next. The one place every creation is held to it; the token a copy of a
    // permanent spell becomes is not created, and is not held to it.
    let mut rooms: Vec<(PlayerId, usize)> = Vec::new();
    // What each enters with is its controller's to choose, in turn order (CR 101.4).
    let order = replace::in_turn_order(cx, tokens.iter().map(|t| t.controller));
    let mut places: Vec<usize> = Vec::new();
    for n in 0..tokens.len() {
        let place = order.as_ref().map_or(n, |order| order[n]);
        let NewToken { card, copy, creator, controller } = tokens[place];
        let made_for = controller;
        if spell.is_none() && *room_left(cx.s(), &mut rooms, made_for) == 0 {
            continue;
        }
        let (card, copy, back_up, faces) = token_faces(cx.cards(), card, copy);
        // Its owner is the player who creates it, whoever will control it (CR 111.2).
        let mut token = Obj::new(card, creator, Zone::GONE);
        token.controller = controller;
        token.copy = copy;
        token.transformed = back_up;
        token.token_faces = faces;
        token.token = true;
        // It is face down before it enters, so its entry is the face-down permanent's (CR 708.3): nothing its card says of how
        // it enters applies (`prepare_entry`), and it is no Aura, no battle and no instant.
        token.face_down = face_down.is_some();
        token.marks.face_down_as = face_down.map(FaceDownAs::from);
        // The token a copy of a permanent spell becomes has what that spell hands on, as a card's permanent does, and its entry
        // is judged with it (CR 614.12).
        if let Some(spell) = spell {
            HandedOn::of(cx.cards(), cx.s().obj(spell.object)).give(&mut token);
        }
        // What it was cast as (CR 712.6d): a double-faced token's face that is up, a bestowed spell's Aura.
        let cast_as = cx.cards().cast_as(&token);
        let id = cx.st().push_obj(token);
        // The token a copy of a permanent spell becomes is "the permanent that spell becomes" (CR 608.3f, 707.10f): the
        // effects of spells and abilities that changed the copy on the stack go on applying to it (CR 400.7a), and it is
        // judged with them as it enters (CR 614.12), as a card's spell is - carried to it now, before its entry is worked out.
        // The spell becomes it now too, so that its entry is judged as the spell's: a replacement asking whether the entering
        // permanent was cast ("enters with ... if you cast it", CR 614.1c, 707.12) finds the copy's cast through the link
        // (`cantrip_mechanics::history::cast_of`), as a card's spell is the entering object itself. A token that does not
        // arrive after all takes the link back (below).
        if let Some(spell) = spell {
            carry_effects(cx, spell.object, id);
            cx.st().update_obj(spell.object, |o| o.became = Some(id));
        }
        let aura = spell.filter(|_| cx.card(cast_as).enchant.is_some());
        let mut entering = Entering {
            tapped,
            counters: entry_counters(with),
            copy,
            // An Aura enters attached to what it targeted (CR 303.4f, 608.3b).
            attach: aura.and_then(|i| i.target(0).object()),
            attach_player: aura.and_then(|i| i.target(0).player()),
            x: spell.map_or(0, |s| s.x),
            transformed: back_up,
            ..Entering::new(id, controller)
        };
        prepare_entry(cx, &mut entering)?;
        // A token that would be a copy of an instant or sorcery card is not created (CR 111.5), nor one with such a face up
        // (CR 701.27j: a copy of a double-faced permanent spell turned over as it would enter).
        let face = entering_card(cx, &entering);
        if instant_or_sorcery(cx.card(face)) {
            continue;
        }
        // Nor one a static ability keeps from entering, as it would exist (CR 614.17d: a token copy of a land under Worms of
        // the Earth): it would cease to exist anywhere but the battlefield (CR 111.7).
        if entry_forbidden(cx, &entering) {
            continue;
        }
        // The token is judged as it would exist on the battlefield (CR 614.12): a token copy as what it copies.
        let (copy, transformed) = (entering.copy, entering.transformed);
        cx.st().update_obj(id, |o| {
            o.copy = copy;
            o.transformed = transformed;
        });
        // A copy of an Aura spell whose target is still legal becomes a token only if, as it would exist, it could legally
        // enchant what the spell targeted; otherwise it isn't created (CR 303.4i, 608.3c, 707.10f) - "can't be enchanted by
        // other Auras" or an Aura that would be a creature (CR 303.4d), which no target check asks.
        if aura.is_some() {
            match attached_entry(cx, &entering, &[id]) {
                AttachedEntry::Stays => continue,
                AttachedEntry::Unattached => (entering.attach, entering.attach_player) = (None, None),
                AttachedEntry::Attached => {}
            }
        }
        // "Create a token attached to [a permanent or player]" (CR 303.4h-i, 301.5e): an Aura that could not enchant it is not
        // created; an Equipment that could not equip it is created unattached; anything else enters unattached.
        let host = stands_for(place).and_then(|asked| hosts.get(asked).copied());
        if let Some(Target::Player(player)) = host {
            // Attached to a player: an Aura that could enchant them, seen as it would exist enchanting them (CR 303.4i, 614.12);
            // nothing else can be attached to a player (CR 303.4h).
            entering.attach_player = Some(player);
            match attached_entry(cx, &entering, &[id]) {
                AttachedEntry::Stays => continue,
                AttachedEntry::Unattached => entering.attach_player = None,
                AttachedEntry::Attached => {}
            }
        } else if let Some(host) = host {
            // CR 614.12: attachment legality is determined as the token would
            // exist on the battlefield, including entry changes and continuous effects.
            let host = host.object();
            let prospective = as_it_would_exist(cx, &entering);
            let chars = prospective.chars;
            let allowed = host.is_some_and(|host| {
                cx.s().obj(host).zone.is(ZoneKind::Battlefield)
                    && crate::attach::host_allows_as(&*cx, id, (&prospective).into(), entering.controller, || prospective.mana_value, host, crate::attach::How::Attaching)
            });
            if chars.has_subtype(Subtype::Aura) {
                if !allowed {
                    continue;
                }
                entering.attach = host;
            } else if (chars.has_subtype(Subtype::Equipment) || chars.has_subtype(Subtype::Fortification)) && allowed {
                entering.attach = host;
            }
        } else if aura.is_none() {
            // An Aura token created attached to nothing in particular chooses what it enchants as it enters, as an Aura card put onto
            // the battlefield does (CR 303.4f), and with nothing it could enchant is not created (CR 303.4g, 111.7): a token copy of an Aura
            // (Yenna, Redtooth Regent), or that of a spell which enters as a copy of one (Copy Enchantment's). A copy of an Aura spell
            // has the spell's target (above).
            let prospective = as_it_would_exist(cx, &entering);
            if prospective.chars.has_subtype(Subtype::Aura) {
                let hosts = crate::attach::aura_hosts(cx, id, &prospective, entering.controller, prospective.mana_value, &[id]);
                match crate::attach::choose_among_hosts(cx, id, entering.controller, hosts)? {
                    crate::attach::HostChoice::None => continue,
                    crate::attach::HostChoice::Unanswered => {}
                    crate::attach::HostChoice::Host(chosen) => {
                        entering.attach = chosen.object();
                        entering.attach_player = chosen.player();
                    }
                }
            }
        }
        // A token enters the battlefield as it is created (CR 111.1): the replacements of a permanent's entry apply to it
        // as to any other's (CR 614.1c-d), "enters tapped" and the counters one gives as it arrives.
        let (from, reason) = if spell.is_some() { (Zone::STACK, ZoneReason::Resolve) } else { (Zone::GONE, ZoneReason::Created) };
        let put_by = PutBy::Player(spell.map_or(creator, |spell| spell.controller));
        let (_, proposed) = moving_proposal(cx, Moving { entering: Some(entering), put_by, ..Moving::to(id, Zone::BATTLEFIELD) }, reason);
        let proposed = ZoneChange { from, ..proposed };
        let change = entry_replacements(cx, &mut entering, proposed);
        // An effect that sends it elsewhere instead (CR 614.1a): a token anywhere but the battlefield ceases to exist
        // (CR 111.7), so it is never created: an entry its own replacement sends elsewhere instead (`Entering::instead`)
        // as much as one another effect does.
        if !change.to.is(ZoneKind::Battlefield) || change.replaced {
            continue;
        }
        arriving.push(TokenEntry { entering: as_replaced(cx, entering, &change), put_by: change.put_by, attacking: change.attacking, asked: stands_for(place), rank: arriving.len() });
        if order.is_some() {
            places.push(place);
        }
        if spell.is_none() {
            *room_left(cx.s(), &mut rooms, made_for) -= 1;
        }
    }
    // They arrive in the order asked for, whoever chose first.
    if order.is_some() {
        let mut placed: Vec<(usize, TokenEntry)> = places.into_iter().zip(arriving).collect();
        placed.sort_by_key(|&(place, _)| place);
        arriving = placed.into_iter().map(|(_, token)| token).collect();
        for (rank, token) in arriving.iter_mut().enumerate() {
            token.rank = rank;
        }
    }
    Ok(arriving)
}

/// A copy of a card (CR 707.12) in the zone the card is in - or was last in, if it has left it (CR 608.2h) - owned and controlled by
/// `controller`, who is to cast it: a card_copy object, not a card, which ceases to exist anywhere but the stack it was cast
/// onto and where it began. None for a player who has left the game (CR 800.4d). Exile is one zone, which the state keeps by owner.
pub fn copy_card(cx: &mut Cx, card: ObjectId, controller: PlayerId) -> Option<ObjectId> {
    let zone = match cx.s().obj(card).zone {
        exile if exile.is(ZoneKind::Exile) => Zone::exile(controller),
        zone => zone,
    };
    copy_card_into(cx, card, controller, zone)
}

/// A copy of an object (CR 707.12) created in `zone`, owned and controlled by `controller`: `copy_card` for a copy made
/// somewhere other than where the object is, or of one that has left its zone (paradigm's "create a copy of this object in
/// exile", CR 702.192a). It copies the object's copiable values as it last existed (CR 707.2, 608.2h): the exceptions of
/// the copy effects on it, its face-down values while it is a face-down permanent, and the face that is up (CR 707.8),
/// as a token copy does (`create_token_copies`). None for a player who has left the game, who would own it: an object of
/// theirs isn't created in any zone (CR 800.4d).
pub fn copy_card_into(cx: &mut Cx, card: ObjectId, controller: PlayerId, zone: Zone) -> Option<ObjectId> {
    let values = cantrip_api::Query::copiable_values(&*cx, card);
    copy_values_into(cx, values, controller, zone)
}

/// `copy_card_into` for copiable values that are no object's: a card an effect names (CR 707.12).
pub fn copy_values_into(cx: &mut Cx, values: Copiable, controller: PlayerId, zone: Zone) -> Option<ObjectId> {
    if !cx.s().in_game(controller) {
        return None;
    }
    let turn = cx.s().turn.number;
    let timestamp = cx.st().timestamp();
    let mut obj = Obj::new(values.card, controller, zone);
    obj.copy = values.has_exceptions().then_some(values);
    (obj.card_copy, obj.controlled_since, obj.timestamp) = (true, turn, timestamp);
    let copy = cx.st().push_obj(obj);
    cx.st().zone_push(zone, copy);
    Some(copy)
}

/// Becomes prepared (CR 723.3a/c): the permanent gains the designation and its controller creates its prepare copy.
pub fn become_prepared(cx: &mut Cx, permanent: ObjectId) {
    if !live(cx.s(), permanent) || !cx.s().obj(permanent).zone.is(ZoneKind::Battlefield) || cx.s().obj(permanent).prepared {
        return;
    }
    let card = layers::chars(cx.cards(), cx.s(), &cx.g.log, permanent).card;
    if cx.cards().get(card).prepare.is_none() {
        return;
    }
    cx.st().update_obj(permanent, |o| o.prepared = true);
    prepared_copy(cx, permanent);
}

/// Becomes unprepared (CR 723.3b): the designation is removed even if the permanent no longer has a prepare spell or
/// its abilities. Infinite Coursework instructs this; every preparation card also loses the designation when its
/// prepare copy becomes cast (CR 723.3c). Expire the old copy's exception permanently without ending it before the next
/// state-based check (CR 704.5e): becoming prepared again creates a new copy, never revives the old one.
pub fn become_unprepared(cx: &mut Cx, permanent: ObjectId) {
    if !live(cx.s(), permanent) || !cx.s().obj(permanent).zone.is(ZoneKind::Battlefield) || !cx.s().obj(permanent).prepared {
        return;
    }
    cx.st().update_obj(permanent, |o| o.prepared = false);
    expire_prepared_copies(cx, permanent);
    cx.state_changed();
}

/// The "for as long as" exemption of a permanent's prepare copies ends permanently when it becomes unprepared or
/// phases out (CR 723.3c, 702.26f): their link to it is severed, so a later preparation or phasing in revives none of
/// them, and the next state-based check ends them (CR 704.5e).
pub(crate) fn expire_prepared_copies(cx: &mut Cx, permanent: ObjectId) {
    let copies: Vec<ObjectId> = cx
        .s()
        .seats()
        .flat_map(|p| cx.s().zone(Zone::exile(p)))
        .copied()
        .filter(|&id| cx.s().obj(id).card_copy && cx.s().obj(id).prepared_from == Some(permanent))
        .collect();
    for copy in copies {
        cx.st().update_obj(copy, |o| o.prepared_from = None);
    }
}

/// The copy of a prepared permanent's prepare spell its controller creates in exile (CR 723.3c), as it becomes prepared
/// or phases in prepared: its prepare spell's characteristics alone, whatever else the permanent's copy effects say.
pub fn prepared_copy(cx: &mut Cx, permanent: ObjectId) {
    let card = layers::chars(cx.cards(), cx.s(), &cx.g.log, permanent).card;
    let Some(spell) = cx.cards().get(card).prepare else { return };
    let spell = cx.cards().id_of(spell);
    let controller = cx.s().obj(permanent).controller;
    let turn = cx.s().turn.number;
    let timestamp = cx.st().timestamp();
    let mut obj = Obj::new(spell, controller, Zone::exile(controller));
    (obj.controlled_since, obj.timestamp, obj.card_copy, obj.prepared_from) = (turn, timestamp, true, Some(permanent));
    let copy = cx.st().push_obj(obj);
    cx.st().zone_push(Zone::exile(controller), copy);
}

/// Copies a spell (CR 707.10): its modes, targets, X and costs are copied, and with `new_targets` the copier may keep
/// or change each target before the copy is put on the stack (CR 707.10c, 115.7d-e). It is not cast, so nothing that
/// watches casts sees it; it ceases to exist when it leaves the stack. Every target of the copy, kept or new, becomes
/// a target of it. Nothing if the spell has no stack or last-known stack record, or `copier` has left the game.
/// A copy of a permanent spell becomes a token as it resolves (CR 707.10f): `resolve_copy_as_token`.
pub fn copy_spell(cx: &mut Cx, spell: ObjectId, copier: PlayerId, new_targets: bool) -> R<Option<ObjectId>> {
    copy_spell_as(cx, spell, copier, new_targets, None)
}

/// `copy_spell`, the copy having `values` as its copiable values where they are given: the spell's own
/// (`Query::copiable_values`) with the exceptions of the copy effect (CR 707.9, 707.9b: "the copy isn't legendary and has
/// starting loyalty X"). They are the copy's from the moment it is created, on the stack and as the token a copy of a
/// permanent spell becomes (CR 707.10f), and a copy of it copies them (CR 707.9b).
pub fn copy_spell_as(cx: &mut Cx, spell: ObjectId, copier: PlayerId, new_targets: bool, values: Option<Copiable>) -> R<Option<ObjectId>> {
    copy_spell_with(cx, spell, copier, &[CopyTargets::choosing_new(new_targets)], values).map(|copies| copies.first().copied())
}

/// "Copy it twice", "copy it for each ..." (CR 707.10): one instruction, `copy_spell` `times` times. Every copy made.
pub fn copy_spell_times(cx: &mut Cx, spell: ObjectId, copier: PlayerId, new_targets: bool, times: u32) -> R<Vec<ObjectId>> {
    copy_spells_times(cx, &[spell], copier, new_targets, times)
}

/// "Copy each of those spells twice" (CR 707.10): one instruction to copy each of `spells` `times` times, for `copier`, who puts
/// all the copies onto the stack in any order, those of one spell among those of another (Finale of Promise's and Display of Power's
/// rulings). An effect that changes how many times a spell is copied applies to each of the spells (`copies_to_make`, CR 614.1a). The copies
/// of one spell are alike but for the place of an additional one, settled first; then the copier says which spell's copy is put next
/// for as long as copies of several are left. Every copy made, in the order they were put onto the stack.
pub fn copy_spells_times(cx: &mut Cx, spells: &[ObjectId], copier: PlayerId, new_targets: bool, times: u32) -> R<Vec<ObjectId>> {
    let copies = vec![CopyTargets::choosing_new(new_targets); times as usize];
    let mut waiting: Vec<(ObjectId, std::collections::VecDeque<(StackItem, bool)>)> = Vec::new();
    for &spell in spells {
        let ready = copies_to_make(cx, spell, copier, &copies, None)?;
        if !ready.is_empty() {
            waiting.push((spell, ready.into()));
        }
    }
    let source = cx.resolving().map(|item| item.object);
    let mut ordered: Vec<(ObjectId, (StackItem, bool))> = Vec::new();
    while let Some(&(first, _)) = waiting.first() {
        let mut at = 0;
        if waiting.len() > 1 {
            let next = RequestKind::ChooseTarget {
                source: source.unwrap_or(first),
                purpose: Purpose::Choose,
                candidates: waiting.iter().map(|&(spell, _)| Target::Object(spell)).collect(),
                optional: false,
                least: 1,
                count: 1,
                any_number: false,
                label: "spell to copy next, the last copy resolving first",
                slot_player: None,
                together: None,
                replacing: None,
                ability: None,
                obliged: None,
            };
            if let Some(Answer::Targets(chosen)) = cx.ask_rule(copier, next)? {
                at = waiting.iter().position(|&(spell, _)| chosen.first() == Some(&Target::Object(spell))).unwrap_or(0);
            }
        }
        let (spell, left) = &mut waiting[at];
        ordered.extend(left.pop_front().map(|copy| (*spell, copy)));
        if left.is_empty() {
            waiting.remove(at);
        }
    }
    let mut made = Vec::new();
    for (spell, (item, chooses)) in ordered {
        made.extend(put_spell_copy(cx, item, spell, copier, chooses)?);
    }
    Ok(made)
}

/// `copy_spell`, the copy targeting `to` ("copy that spell, and the copy targets the chosen player or permanent"): each target
/// the spell has is `to` for the copy, and none is chosen. No copy is made where `to` isn't a legal target for each of them, one
/// instance of "target" can't have it twice (CR 115.3), or the spell has no target.
pub fn copy_spell_targeting(cx: &mut Cx, spell: ObjectId, copier: PlayerId, to: Target) -> R<Option<ObjectId>> {
    copy_spell_with(cx, spell, copier, &[CopyTargets::This(to)], None).map(|copies| copies.first().copied())
}

/// What the copy of a spell or ability targets (CR 707.10, 707.10c).
#[derive(Clone, Copy)]
enum CopyTargets {
    /// What the spell does.
    Same,
    /// Its copier may choose new targets.
    MayChooseNew,
    /// This, for each target the spell has.
    This(Target),
}

impl CopyTargets {
    fn choosing_new(new_targets: bool) -> CopyTargets {
        if new_targets { CopyTargets::MayChooseNew } else { CopyTargets::Same }
    }
}

/// The targets of a spell or ability and the player each is for (`StackItem::slot_players`), as they are changed.
type Retargeted = (Vec<Target>, Vec<Option<PlayerId>>);

/// What target `slot` of `item` could be as its targets are changed or chosen anew (CR 115.7, 707.10c), the item's targets being
/// `targets` for the players `players` and its filter reading `earlier`: each candidate of its slot with the player it would be for. A target
/// of a slot for each opponent or player (`TargetSpec::is_for_each`) may become one for any of them that no other of the slot's targets is
/// for - those of the item's controller now, whoever its targets were chosen for, since only the final set of targets is judged (CR
/// 115.7e, 109.5; Commandeer's ruling).
fn new_targets(q: &dyn Query, asker: &Asker, item: &StackItem, targets: &[Target], players: &[Option<PlayerId>], earlier: &[Target], slot: usize) -> Vec<(Target, Option<PlayerId>)> {
    let (cards, s) = (q.card_table(), q.state());
    let Some(spec) = crate::resolve::for_each_spec(cards, s, item, slot) else {
        let Some((spec, slot_player)) = crate::resolve::slot_spec(cards, s, item, slot) else { return Vec::new() };
        return crate::targets::item_target_candidates(q, asker, &spec, earlier, item, slot_player).into_iter().map(|t| (t, None)).collect();
    };
    let run = s.spec_targets(item, s.spec(item, slot) as usize);
    let held = |p: PlayerId| run.clone().any(|other| other != slot && targets[other] != Target::None && players[other] == Some(p));
    crate::resolve::players_for_each(s, &spec, item.controller)
        .filter(|&p| !held(p))
        .flat_map(|p| {
            let spec = crate::resolve::players_slot(s, &spec, p);
            crate::targets::item_target_candidates(q, asker, &spec, earlier, item, Some(p)).into_iter().map(move |t| (t, Some(p)))
        })
        .collect()
}

/// The targets of `item`, each one it has changed to `to`, if they are then all legal (CR 115.7a judges a change the same way).
fn all_targets_changed_to(q: &crate::resolve::Reader, item: &StackItem, to: Target) -> Option<Retargeted> {
    let changed: Vec<Target> = q.state.targets(item).iter().map(|&t| if t == Target::None { t } else { to }).collect();
    let of = q.state.spec_of(item);
    let chosen: Vec<usize> = (0..changed.len()).filter(|&slot| changed[slot] != Target::None).collect();
    let asker = crate::resolve::item_targeting_asker(q, item);
    let mut players = q.state.slot_players(item);
    let legal = chosen.iter().all(|&slot| {
        // Of one slot, no second target could be `to` too (`distinct`), so none of the others holds the player it is for.
        let mut alone = vec![Target::None; changed.len()];
        alone[slot] = to;
        let Some((_, player)) = new_targets(q, &asker, item, &alone, &players, &changed[..slot], slot).into_iter().find(|&(t, _)| t == to) else { return false };
        if player.is_some() {
            players[slot] = player;
        }
        crate::resolve::for_each_spec(q.cards, q.state, item, slot).is_some()
            || crate::resolve::slot_spec(q.cards, q.state, item, slot).is_some_and(|(spec, _)| fits_together(q, item, &changed, slot, &spec, to))
    });
    let distinct = chosen.iter().enumerate().all(|(n, &slot)| chosen[..n].iter().all(|&other| of[other] != of[slot]));
    (!chosen.is_empty() && legal && distinct).then_some((changed, players))
}

/// What a spell or ability "could target" (Radiant Performer, CR 707.10d): the permanents and players, its present targets
/// among them, that would be legal for every target of the spell (`Target::Object`) or ability (`Target::Ability`)
/// `of` names, judged as that spell's or ability's own (its controller and source). One that has
/// left the stack is judged as it last was there (CR 608.2h): Zada, Hedron Grinder copies a spell countered in response.
/// Nothing for what is neither, or that has no target.
pub fn things_it_could_target(q: &crate::resolve::Reader, of: Target) -> Vec<Target> {
    let Some(item) = copied_item(q.state, of) else { return Vec::new() };
    let current = q.state.targets(&item).to_vec();
    let Some(first) = current.iter().position(|&t| t != Target::None) else { return Vec::new() };
    let asker = crate::resolve::item_targeting_asker(q, &item);
    // Every target is changed, so none of the others holds a player.
    let alone = vec![Target::None; current.len()];
    new_targets(q, &asker, &item, &alone, &q.state.slot_players(&item), &current[..first], first)
        .into_iter()
        .map(|(t, _)| t)
        .filter(|&t| match t {
            Target::Player(_) => true,
            Target::Object(id) => q.state.obj(id).zone.is(ZoneKind::Battlefield),
            _ => false,
        })
        .filter(|t| all_targets_changed_to(q, &item, *t).is_some())
        .collect()
}

/// "Double the value of X" of a spell on the stack (CR 107.3): the X its object and its stack item were given as it was cast, which
/// must stay the same number. A spell that has left the stack has no X to change.
pub fn double_x(cx: &mut Cx, spell: ObjectId) {
    change_x(cx, Target::Object(spell), |x| x * 2);
}

/// "Have the value of X become [x]" (CR 107.3) for the spell (`Target::Object`) or ability (`Target::Ability`) on the stack that `of`
/// names.
pub fn set_x(cx: &mut Cx, of: Target, x: u32) {
    change_x(cx, of, |_| x);
}

/// The X of what `of` names on the stack becomes `to` of what it is. Its targets, how many they are (`counted`) and how a total was
/// divided among them (`shares`) were chosen as it was announced (CR 601.2c-d) and stay. An ability's X is its stack item's alone, a
/// spell's is its object's too.
fn change_x(cx: &mut Cx, of: Target, to: impl Fn(u32) -> u32) {
    let Some(at) = named_on_stack(cx.s(), of) else { return };
    let mut item = cx.s().stack[at];
    item.x = to(item.x);
    cx.st().stack_set(at, item);
    if item.kind == StackKind::Spell {
        cx.st().update_obj(item.object, |o| o.x = item.x);
    }
}

/// "Copy that spell or ability for each ... Each copy targets a different one of those" (CR 707.10): one instruction,
/// `copy_spell_targeting` for the spell (`Target::Object`) or ability (`Target::Ability`) that `of` names, once for each of `to`.
pub fn copy_targeting_each(cx: &mut Cx, of: Target, copier: PlayerId, to: &[Target]) -> R<()> {
    match of {
        Target::Object(spell) => {
            let copies: Vec<CopyTargets> = to.iter().map(|&to| CopyTargets::This(to)).collect();
            copy_spell_with(cx, spell, copier, &copies, None)?;
        }
        Target::Ability(_) => {
            for &to in to {
                copy_ability_with(cx, of, copier, CopyTargets::This(to))?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// The stack item of the spell (`Target::Object`) or ability (`Target::Ability`) `of` names, as a copy is made of it: as it is on
/// the stack, or as a spell or an activated ability that has left it last was there (CR 707.10, 608.2h), keeping its targets, X
/// and modes.
fn copied_item(s: &GameState, of: Target) -> Option<StackItem> {
    match (named_on_stack(s, of), of) {
        (Some(at), _) => Some(s.stack[at]),
        (None, Target::Object(spell)) => s.left_stack(spell).copied(),
        (None, Target::Ability(serial)) => s.left_ability(serial).copied(),
        _ => None,
    }
}

/// One instruction to copy a spell (CR 707.10): the copies it makes (`copies_to_make`), put onto the stack in their order.
fn copy_spell_with(cx: &mut Cx, spell: ObjectId, copier: PlayerId, copies: &[CopyTargets], values: Option<Copiable>) -> R<Vec<ObjectId>> {
    let mut made = Vec::new();
    for (item, chooses) in copies_to_make(cx, spell, copier, copies, values)? {
        made.extend(put_spell_copy(cx, item, spell, copier, chooses)?);
    }
    Ok(made)
}

/// What an instruction to copy a spell makes, before any of it is put onto the stack: a copy for each of `copies`, in that
/// order, those that can't be made left out, and for each whether its copier may choose new targets for it. "If you would copy
/// a spell one or more times, instead copy it that many times plus an additional time. You may choose new targets for the
/// additional copy" (Twinning Staff, CR 614.1a) is asked of the whole instruction, here, so for every way a spell is copied: what it adds are more copies like these (`values`), each with a choice of new targets even where
/// the instruction gives none. The copier says where each of those comes among the others (Twinning Staff's ruling), which is
/// asked only where they aren't all alike.
fn copies_to_make(cx: &mut Cx, spell: ObjectId, copier: PlayerId, copies: &[CopyTargets], values: Option<Copiable>) -> R<Vec<(StackItem, bool)>> {
    let mut ready = Vec::new();
    for &targets in copies {
        let Some(mut item) = spell_copy(cx, spell, copier, values) else { return Ok(Vec::new()) };
        if let CopyTargets::This(to) = targets {
            let Some((changed, players)) = all_targets_changed_to(&cx.reader(), &item, to) else {
                cx.st().update_obj(item.object, |o| o.zone = Zone::GONE);
                continue;
            };
            cx.st().change_item_targets(&mut item, &changed, &players);
        }
        ready.push((item, matches!(targets, CopyTargets::MayChooseNew)));
    }
    let count = ready.len() as u32;
    let additional = crate::replace::spell_copy_count(cx, spell, copier, count).saturating_sub(count);
    let alike = ready.iter().all(|&(_, chooses)| chooses);
    for _ in 0..additional {
        let Some(item) = spell_copy(cx, spell, copier, values) else { break };
        let mut at = ready.len();
        if !alike {
            let heading = "How many of the copies to put onto the stack before the additional copy (the last one resolves first)";
            let place = RequestKind::ChooseNumber { source: spell, least: 0, most: at as u32, heading };
            if let Some(Answer::Announce(before)) = cx.ask_rule(copier, place)? {
                at = before as usize;
            }
        }
        ready.insert(at, (item, true));
    }
    Ok(ready)
}

/// A copy of `spell` for `copier` (CR 707.10), created but not yet put onto the stack: its stack item, with the spell's own
/// targets. None if the spell can't be copied, there is no record of it on the stack, or `copier` has left the game.
fn spell_copy(cx: &mut Cx, spell: ObjectId, copier: PlayerId, values: Option<Copiable>) -> Option<StackItem> {
    let mut item = copied_item(cx.s(), Target::Object(spell))?;
    // "This spell can't be copied" (Choreographed Sparks): the 'can't' beats the copy effect (CR 101.2, 707.10), which does nothing.
    if cx.chars(spell).keywords.has(Keyword::CantBeCopied) {
        return None;
    }
    if cx.s().player(copier).lost {
        return None;
    }
    let original = cx.s().obj(spell).clone();
    // An instant or sorcery, or a permanent spell (a copy of one becomes a token as it resolves, CR 707.10f).

    let turn = cx.s().turn.number;
    let timestamp = cx.st().timestamp();
    let mut obj = original.clone();
    (obj.owner, obj.controller, obj.zone, obj.timestamp, obj.controlled_since) = (copier, copier, Zone::STACK, timestamp, turn);
    // A spell copy is not the designated physical commander card.
    obj.commander = false;
    obj.commander_id = None;
    obj.commander_return_pending = false;
    // A copy was paid for by no one: no mana spent (CR 707.10), so none of what mana does to the spell it pays for
    // (CR 106.6: Cavern of Souls' "can't be countered") is the copy's. What the original gained as it was cast (Arena of
    // Glory's haste, Serra Paragon's ability) is an effect on the original alone, and no copiable value (CR 707.2).
    obj.spent = ManaPool::default();
    // Nor was it cast (CR 707.10): it was cast from no zone (Sevinne's Reclamation's copy, not cast from a graveyard,
    // does not copy itself), at no time (Necromancy's "if you cast it any time a sorcery couldn't have been cast"),
    // and by no way a permanent gave. What was chosen and
    // paid as the original was cast is the copy's too: X, kicks, other additional costs, gift and the alternative
    // cost (`x`, `kicked`, `paid`, `gift`, `cast_way`), with its copiable values (`card`, `copy`, CR 707.2) and the
    // face it is (`transformed`, `face_down`). Its object was never cast, so the history has no cast of it either.
    obj.cast_from = None;
    obj.marks = Marks { cant_be_countered: false, untimely_by_own_flash: false, ..original.marks };
    (obj.card_copy, obj.prepared_from, obj.prepared, obj.became) = (true, None, false, None);
    // A new object, with no counters (CR 707.2: counters are not copied).
    obj.clear_counters();
    // A copy of a face-down spell (cast by morph or disguise, CR 708.4) copies its copiable values, the face-down values
    // (CR 707.2, 708.2), and not its face-down status: a face-up spell that is that nameless 2/2, with no card behind it
    // to look at or turn face up (CR 707.10; the Clone example of CR 707.2), and the token it becomes is the same.
    if let Some(face_down) = original.face_down_values() {
        (obj.card, obj.copy, obj.face_down) = (face_down, None, false);
        obj.marks.face_down_as = None;
    }
    if let Some(values) = values {
        // A copy of a double-faced spell is double-faced, each of its faces under the exceptions (CR 707.10g); any other spell's
        // values are over the card it is, which a mutating copy still needs. A copy of a Room spell is the half the original was
        // cast as (CR 709.5b, 707.10), under them.
        if values.faces().is_some() {
            (obj.card, obj.copy, obj.transformed, obj.token_faces) = token_faces(cx.cards(), values.card, Some(values));
        } else if let Some(door) = original.copy.filter(|_| spell_door(cx.cards(), &original) != 0) {
            obj.copy = Some(Copiable { card: door.card, ..values });
        } else {
            obj.copy = Some(values);
        }
    }
    let copy = cx.st().push_obj(obj);
    item.object = copy;
    item.controller = copier;
    item.serial = 0;
    // A copy is put onto the stack as it is created (CR 707.10, 701.27g).
    item.since = cx.g.log.len() as u32;
    // A copy is not cast (CR 707.10).
    item.cast_known = u32::MAX;
    Some(item)
}

/// Puts the copy `item` is of `spell` (`spell_copy`) onto the stack, once `copier` has chosen new targets for it where they may
/// (CR 707.10c).
fn put_spell_copy(cx: &mut Cx, mut item: StackItem, spell: ObjectId, copier: PlayerId, new_targets: bool) -> R<Option<ObjectId>> {
    let copy = item.object;
    let original = cx.s().targets(&item).to_vec();
    // In the history before its targets are chosen, as an ability's copy is (`copy_ability_with`): they are judged as those of the spell it is a
    // copy of (`History::original_spell`), which was cast where the copy never is. What triggers on it does once it is on the stack.
    settle_at_once(cx);
    let (copied, at) = (Event::Copied { copy, original: spell, player: copier }, cx.g.log.len());
    cx.record(copied);
    if new_targets && cx.s().in_game(copier) {
        item.since = cx.g.log.len() as u32;
        item = retarget(cx, item, spell, copier)?;
    }
    // A copier who conceded as they were asked has left the game: the copy is not put onto the stack under their control
    // (CR 800.4b), and one they would own isn't created (CR 800.4d).
    if !cx.s().in_game(copier) {
        cx.st().update_obj(copy, |o| o.zone = Zone::GONE);
        return Ok(None);
    }
    // The copy is put onto the stack only after its targets are chosen (CR 707.10c).
    item.since = cx.g.log.len() as u32;
    cx.st().zone_push(Zone::STACK, copy);
    cx.st().stack_push(item);
    copy_amounts_paid(cx, spell, copy, copier);
    let item = *cx.s().stack.last().expect("the copy was just put on the stack");
    let targets = cx.s().targets(&item).to_vec();
    // Those it keeps, no player chose for it (CR 707.10).
    let chosen = targets != original;
    became_targets(cx, targets, &item);
    if chosen {
        targets_chosen(cx, &item);
    }
    crate::library_visibility::sync(cx);
    crate::settle::collect_triggers(cx, &copied, None, at);
    Ok(Some(copy))
}

/// Whether `e` is the replacement effect a spell has from what was paid for it as an additional cost of any amount of mana a permanent
/// offers (`CostOption::any_number`).
fn is_amount_paid(cards: &CardTable, e: &ContinuousEffect) -> bool {
    matches!(e.kind, EffectKind::Replacement { card, index, .. } if cards.get(card).cost_options.iter().any(|option| option.any_number == Some(index)))
}

/// Whether `e` is what was paid for a spell (`is_amount_paid`) that has left the stack while something still on it could copy that spell
/// as it last was there (CR 707.10, 608.2h): Donal, Herald of Wings's ability, the spell countered in response. It applies to
/// nothing meanwhile (CR 400.7), and is kept for the copy to read (`copy_amounts_paid`).
pub(crate) fn may_yet_be_copied(cx: &Cx, e: &ContinuousEffect) -> bool {
    !cx.s().stack.is_empty() && is_amount_paid(cx.cards(), e) && cx.s().left_stack(e.affected).is_some()
}

/// What was paid for `spell` as an additional cost of any amount of mana a permanent offers (`CostOption::any_number`) counts as
/// paid for its copy (CR 118.8, 707.10: a copy copies the decisions about additional costs), so the replacement effect that came
/// of it applies to the copy too, with the same number.
fn copy_amounts_paid(cx: &mut Cx, spell: ObjectId, copy: ObjectId, copier: PlayerId) {
    let cards = cx.cards();
    let amounts: Vec<ContinuousEffect> = cx.s().effects.iter().filter(|e| e.affected == spell && is_amount_paid(cards, e)).copied().collect();
    for effect in amounts {
        let timestamp = cx.st().timestamp();
        cx.st().effect_push(ContinuousEffect { affected: copy, controller: copier, timestamp, ..effect });
        cx.state_changed();
    }
}

/// Copies the activated or triggered ability on the stack that `ability` names (`Target::Ability`, its serial) for
/// `copier` (CR 707.10): another instance of it, put onto the stack above everything, with the original's source (the
/// Lithoform Engine ruling), targets, modes, X, what it triggered on and the objects its costs were paid with (CR 707.10:
/// "the objects used to pay the costs of the original"). It was not activated or triggered (CR 707.10), so nothing that
/// triggers on activations sees it, and no cost is paid for it. An activated ability that has left the stack, countered or
/// resolved, is copied as it last was there (the Rings of Brighthearth ruling: the copy is made "even if that ability is
/// countered"); what copies a triggered ability targets it, and copies nothing once it is gone. With `new_targets` the
/// copier may choose new targets (CR 707.10c) as for a spell (`retarget`). Rings of Brighthearth, Kurkesh, Illusionist's
/// Bracers, Battlemage's Bracers and Locus of Enlightenment copy activated abilities; Lithoform Engine, Return the Favor and
/// Strionic Resonator target one. The copy's serial, or nothing if no such ability is to be found or `copier` has left the
/// game.
pub fn copy_ability(cx: &mut Cx, ability: Target, copier: PlayerId, new_targets: bool) -> R<Option<u32>> {
    copy_ability_with(cx, ability, copier, if new_targets { CopyTargets::MayChooseNew } else { CopyTargets::Same })
}

fn copy_ability_with(cx: &mut Cx, ability: Target, copier: PlayerId, new_targets: CopyTargets) -> R<Option<u32>> {
    let Target::Ability(serial) = ability else { return Ok(None) };
    let Some(mut item) = copied_item(cx.s(), ability) else { return Ok(None) };
    // "This ability can't be copied" (Gogo, Master of Mimicry): the 'can't' beats the copy effect (CR 101.2, 707.10), which does
    // nothing.
    if matches!(cx.cards().ability(item.ability), AbilityDef::Activated(a) if a.cant_be_copied) {
        return Ok(None);
    }
    if cx.s().player(copier).lost {
        return Ok(None);
    }
    // It keeps the copied ability's serial until it has one of its own, so its targets are judged as that activation's
    // (`resolve::judged_data`).
    item.controller = copier;
    item.copied = true;
    // A copy is put onto the stack as it is created (CR 707.10).
    item.since = cx.g.log.len() as u32;
    item.tapped_since = item.since;
    // A copy that would target something it can't is not made, so nothing is recorded of one.
    let mut changed = Retargeted::default();
    if let CopyTargets::This(to) = new_targets {
        let Some(targets) = all_targets_changed_to(&cx.reader(), &item, to) else { return Ok(None) };
        changed = targets;
    }
    // Reserve the copy's identity without putting an incompletely retargeted item on the stack. Cost queries made
    // while choosing targets follow the original activation, and the original ability remains a distinct candidate.
    item.serial = cx.st().timestamp();
    cx.record(Event::AbilityCopied { copy: item.serial, original: serial });
    let copied = cx.s().targets(&item).to_vec();

    match new_targets {
        CopyTargets::Same => {}
        CopyTargets::MayChooseNew => {
            item = retarget(cx, item, item.object, copier)?;
            // As for a spell's copy (CR 800.4b, 800.4d): its copier left as they were asked.
            if !cx.s().in_game(copier) {
                return Ok(None);
            }
        }
        CopyTargets::This(_) => cx.st().change_item_targets(&mut item, &changed.0, &changed.1),
    }
    item.since = cx.g.log.len() as u32;
    item.tapped_since = item.since;
    cx.st().stack_push(item);
    let item = *cx.s().stack.last().expect("the ability copy was just put on the stack");
    // Each object or player it targets becomes a target once, however many of its slots name it (CR 115.2).
    let targets = cx.s().targets(&item).to_vec();
    // Those it keeps, and one the effect names, no player chose for it (CR 707.10, 707.10e).
    let chosen = matches!(new_targets, CopyTargets::MayChooseNew) && targets != copied;
    became_targets(cx, targets, &item);
    if chosen {
        targets_chosen(cx, &item);
    }
    Ok(Some(item.serial))
}

/// "You may choose new targets" (CR 115.7d-e, 707.10c): for each target occurrence, either keep its original
/// identity or choose a different target. The completed set, not an intermediate set, must be legal; an original
/// target that was already illegal may remain unchanged. `asked_about` names the original object in the prompt (a spell, or
/// an ability's source); an ability on the stack is named by its serial too (`RequestKind::ChooseTarget::ability`), and a
/// copy of a spell or ability being made is asked about as the copy (`Retargeting::copy`). Copies are not put on the stack until this returns; an existing
/// spell or ability is updated only after it returns. A player may leave the game at any of its questions (CR 104.3a): what
/// is offered from there on is read anew, and nothing more is asked of a spell or ability that left with them (CR 800.4a).
fn retarget(cx: &mut Cx, mut item: StackItem, asked_about: ObjectId, chooser: PlayerId) -> R<StackItem> {
    // The chooser decides; the spell or ability's controller supplies "you"
    // and determines whose hexproof is relevant (CR 115.7d).
    let asker = crate::resolve::item_targeting_asker(&*cx, &item);
    let (original, of) = (cx.s().targets(&item).to_vec(), cx.s().spec_of(&item).to_vec());
    // Which ability the question is about, when it is one on the stack (CR 115.7d): its source alone does not say, since two
    // of its abilities may be there and it may have left (CR 113.7a). An ability copy whose targets are chosen as it is made
    // is on no stack yet (CR 707.10c), and is not the ability it copies: its question says the targets are the copy's. So
    // does a spell copy's, whose object is on no stack yet either and is not the spell `asked_about` names.
    let ability = (item.kind != StackKind::Spell && cx.s().stack.iter().any(|i| i.kind != StackKind::Spell && i.serial == item.serial))
        .then_some(item.serial);
    let copy = if item.kind == StackKind::Spell {
        !cx.s().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == item.object)
    } else {
        ability.is_none()
    };
    // Each empty answer retains that occurrence, including an illegal or gone
    // object. Never put such an object into a target-candidate UI (CR 115.7d).
    let mut retry = false;
    loop {
        let (mut targets, mut players) = (original.clone(), cx.s().slot_players(&item));
        let mut next = 0;
        while let Some(&current) = original.get(next) {
            let index = next;
            next += 1;
            if current == Target::None { continue; }
            let run = cx.s().spec_targets(&item, of[index] as usize);
            let mut candidates = new_targets(&*cx, &asker, &item, &targets, &players, &targets[..run.start], index);
            candidates.retain(|(candidate, _)| *candidate != current && !targets[run.start..index].contains(candidate));
            let Some(&(_, first)) = candidates.first() else { continue };
            // The player the question is about, where every candidate is for the same one.
            let slot_player = first.filter(|_| candidates.iter().all(|&(_, player)| player == first));
            let label = match (retry, copy) {
                (true, false) => "Those targets can't be chosen together. Choose a new target or none to keep the current one.",
                (false, false) => "Choose a new target or none to keep the current one.",
                (true, true) => "Those targets can't be chosen together. Choose a new target for the copy, or none to keep the one it copied.",
                (false, true) => "Choose a new target for the copy, or none to keep the one it copied.",
            };
            let replacing = Retargeting { index: index as u32, current, copy: copy.then_some(item.kind) };
            let ask = RequestKind::ChooseTarget { replacing: Some(replacing), label, slot_player, source: asked_about,
                purpose: Purpose::Targets, candidates: candidates.iter().map(|&(t, _)| t).collect(), optional: true, least: 0, count: 1,
                any_number: false, together: None, ability, obliged: None };
            match cx.ask_anew(chooser, ask, false)? {
                Some(Answer::Targets(chosen)) => {
                    if let Some(&(to, player)) = chosen.first().and_then(|chosen| candidates.iter().find(|(t, _)| t == chosen)) {
                        targets[index] = to;
                        if player.is_some() {
                            players[index] = player;
                        }
                    }
                }
                Some(_) => {}
                None if left_with_a_player(cx.s(), &item) => return Ok(item),
                None => next = index,
            }
        }
        if targets == original { break; }
        // Only the completed assignment is judged (CR 115.7e). The changed
        // targets must be legal; an unchanged target already illegal may stay,
        // but one that was legal may not become illegal because of a change. What was illegal is asked now: one that left
        // the game as this was chosen (CR 800.4a) is, whatever is changed.
        let originally_legal: Vec<bool> = (0..original.len())
            .map(|at| crate::resolve::target_legal(cx.cards(), cx.s(), &cx.g.log, &item, at))
            .collect();
        let mark = cx.s().mark();
        let mut trial = item;
        cx.st().change_item_targets(&mut trial, &targets, &players);
        let distinct = (0..targets.len()).all(|at| targets[at] == Target::None ||
            (0..at).all(|other| of[other] != of[at] || targets[other] != targets[at]));
        let legal = distinct && (0..targets.len()).all(|at| {
            targets[at] == Target::None ||
                (targets[at] == original[at] && !originally_legal[at]) ||
                crate::resolve::target_legal(cx.cards(), cx.s(), &cx.g.log, &trial, at)
        });
        cx.st().revert(mark);
        if legal {
            cx.st().change_item_targets(&mut item, &targets, &players);
            break;
        }
        // The player can always leave every original target alone. Ask again
        // when the chosen final combination cannot legally coexist.
        retry = true;
    }
    Ok(item)
}

/// Where the spell (`Target::Object`) or the activated or triggered ability (`Target::Ability`) `of` names is on the stack, if
/// it is there. Asked again after every question: a player who concedes at one takes what is theirs off the stack (CR 800.4a),
/// that spell or ability or one below it.
fn named_on_stack(s: &GameState, of: Target) -> Option<usize> {
    match of {
        Target::Object(o) => s.stack.iter().position(|i| i.kind == StackKind::Spell && i.object == o),
        Target::Ability(serial) => s.stack.iter().position(|i| i.kind != StackKind::Spell && i.serial == serial),
        _ => None,
    }
}

/// Whether a spell or ability left the game with a player who has (CR 800.4a): its controller, or a spell's owner.
fn left_with_a_player(s: &GameState, item: &StackItem) -> bool {
    !s.in_game(item.controller) || item.kind == StackKind::Spell && cantrip_state::departed(s, item.object)
}

/// Whether target `slot` of `item`, its targets being `targets`, changed to `to` keeps the targets of its slot as the rule of
/// its targets together allows (`TargetSpec::together`, CR 115.7a, 601.2c), with the count they were chosen with; true
/// for a slot with none.
fn fits_together(q: &crate::resolve::Reader, item: &StackItem, targets: &[Target], slot: usize, spec: &TargetSpec, to: Target) -> bool {
    if spec.together.is_none() {
        return true;
    }
    let mut changed = targets.to_vec();
    changed[slot] = to;
    crate::resolve::together_legal(q.cards, q.state, q.events, item, &changed, slot, spec)
}

/// `chooser` may choose new targets for the spell or ability on the stack that `of` names (CR 115.7d-f): a `Target::Object`
/// spell (Sudden Substitution's "then the spell's controller may choose new targets for it", Invert Polarity, Speedball) or a
/// `Target::Ability` activated or triggered ability (Deflecting Swat's "target spell or ability"). Any number of its targets
/// may be left as they are, even illegal ones; each new one must be legal and leave the unchanged legal ones legal, judged
/// only as the completed set (CR 115.7e); a divided total keeps its division (CR 115.7f). Its targets are judged as the
/// spell's or ability's own (its source and controller), whoever chooses. Nothing for anything not on the stack, or with no
/// targets (a mana ability never is there, CR 605.3b). Each new target becomes a target of it (CR 601.2c, 602.2b, 603.3d).
pub fn choose_new_targets(cx: &mut Cx, of: Target, chooser: PlayerId) -> R<()> {
    let Some(at) = named_on_stack(cx.s(), of) else { return Ok(()) };
    let item = cx.s().stack[at];
    let before = cx.s().targets(&item).to_vec();
    let after = retarget(cx, item, item.object, chooser)?;
    let Some(at) = named_on_stack(cx.s(), of) else { return Ok(()) };
    cx.st().stack_set(at, after);
    let now = cx.s().targets(&after).to_vec();
    let new: Vec<Target> = now.iter().copied().filter(|t| !before.contains(t)).collect();
    became_targets(cx, new, &after);
    // Two targets changed each to the other were chosen, though neither newly became a target.
    if now != before {
        targets_chosen(cx, &after);
    }
    Ok(())
}

/// What `change_target` may change each target to, legal targets all.
#[derive(Clone, Copy)]
pub enum NewTarget {
    Any,
    /// Only one this allows: "the new target must be a player".
    Where(fn(&dyn Query, Target) -> bool),
    /// Only this permanent: "to this creature".
    This(ObjectId),
}

impl NewTarget {
    fn allows(self, q: &dyn Query, t: Target) -> bool {
        match self {
            NewTarget::Any => true,
            NewTarget::Where(new) => new(q, t),
            NewTarget::This(to) => t == Target::Object(to),
        }
    }
}

/// "Change the target of target spell or ability" (CR 115.7a), a spell or an ability on the stack: each target must be changed
/// to another legal target (its current one is never offered), and must be if it can be. If any target has no other legal
/// target, none changes (CR 115.7a, 115.7e). A target with exactly one other choice is changed without asking. Legality is the
/// spell's or ability's own (its source and controller); `chooser` is who answers. Each new target becomes a target. An
/// effect that says what the new target must be ("The new target must be a player": Rebound, Reflecting Mirror) gives it as
/// `new`: a target is then changed only to another legal one `new` allows, and none is changed if any target has none. One that
/// names the new target itself ("change the target of target spell ... to this creature": Muck Drubb) gives the object
/// (`NewTarget::This`): every target becomes it or none does, and nothing happens if it has left the battlefield.
pub fn change_target(cx: &mut Cx, of: Target, chooser: PlayerId, new: NewTarget) -> R<()> {
    // Where a player leaves the game as it is chosen (CR 104.3a), what can be changed to what is worked out again without what
    // left with them (CR 800.4a): a target already chosen may be gone, or have nowhere left to go.
    let (at, mut item, (changed, players)) = 'anew: loop {
        let Some(at) = named_on_stack(cx.s(), of) else { return Ok(()) };
        let item = cx.s().stack[at];
        let count = item.target_count as usize;
        // Its targets are judged as the spell or ability it is (CR 607.5).
        let asker = crate::resolve::item_targeting_asker(&*cx, &item);
        let all = cx.s().targets(&item).to_vec();
        // What the targets are judged with: where the new one is given, the final set is known, and only that is judged (CR
        // 115.7e).
        let judged = match new {
            NewTarget::This(to) => {
                if !live(cx.s(), to) || !cx.s().obj(to).zone.is(ZoneKind::Battlefield) {
                    return Ok(());
                }
                // One instance of "target" can't have it twice (CR 115.3).
                let spec_of = cx.s().spec_of(&item);
                let chosen: Vec<usize> = (0..count).filter(|&slot| all[slot] != Target::None).collect();
                if chosen.iter().enumerate().any(|(n, &slot)| chosen[..n].iter().any(|&other| spec_of[other] == spec_of[slot])) {
                    return Ok(());
                }
                all.iter().map(|&t| if t == Target::None { t } else { Target::Object(to) }).collect()
            }
            NewTarget::Any | NewTarget::Where(_) => all.clone(),
        };
        // Nobody is asked anything when some target has nowhere else to go, since then nothing changes at all.
        let mut options: Vec<Vec<(Target, Option<PlayerId>)>> = Vec::with_capacity(count);
        // Every target is changed, so none holds the player it was for: which of a slot's targets is for whom is the final set's (CR
        // 115.7e), each player's for one of them at most (`all_for_others`).
        let nobody = vec![Target::None; count];
        let mut players = cx.s().slot_players(&item);
        for slot in 0..count {
            // A slot that chose no target has none to change.
            if all[slot] == Target::None {
                options.push(Vec::new());
                continue;
            }
            let together = crate::resolve::slot_spec(cx.cards(), cx.s(), &item, slot).map(|(spec, _)| spec);
            let others: Vec<(Target, Option<PlayerId>)> = new_targets(&*cx, &asker, &item, &nobody, &players, &judged[..slot], slot)
                .into_iter()
                .filter(|&(t, _)| t != all[slot] && new.allows(cx, t) && together.is_none_or(|spec| fits_together(&cx.reader(), &item, &judged, slot, &spec, t)))
                .collect();
            if others.is_empty() {
                return Ok(());
            }
            options.push(others);
        }
        if !all_for_others(&options, &[]) {
            return Ok(());
        }
        if let NewTarget::This(_) = new {
            for (slot, others) in options.iter().enumerate() {
                if let Some(&(_, Some(player))) = others.first() {
                    players[slot] = Some(player);
                }
            }
            break (at, item, (judged, players));
        }
        let mut changed = all.clone();
        // What the slots for each opponent or player before this one took, each for its player.
        let mut taken: Vec<(Target, PlayerId)> = Vec::new();
        for slot in 0..count {
            let mut others = options[slot].clone();
            // One for a player another target is for, or that leaves a later one nowhere to go, isn't in the final set.
            others.retain(|&(t, player)| {
                player.is_none_or(|p| !taken.iter().any(|&(other, held)| other == t || held == p) && all_for_others(&options[slot + 1..], &[&taken[..], &[(t, p)]].concat()))
            });
            // A slot whose targets together are judged judges each new target with the ones already changed (CR 115.7a, 601.2c).
            if let Some((spec, _)) = crate::resolve::slot_spec(cx.cards(), cx.s(), &item, slot).filter(|(spec, _)| spec.together.is_some()) {
                others.retain(|&(t, _)| fits_together(&cx.reader(), &item, &changed, slot, &spec, t));
            }
            let others_for = others;
            let others: Vec<Target> = others_for.iter().map(|&(t, _)| t).collect();
            if others.is_empty() {
                continue;
            }
            let new = if others.len() == 1 {
                others[0]
            } else {
                // Which ability it is, when it is one, as `retarget` names it (CR 115.7a).
                let ask = RequestKind::ChooseTarget { replacing: None, label: "", slot_player: None, together: None,
                    source: item.object,
                    ability: (item.kind != StackKind::Spell).then_some(item.serial),
                    purpose: Purpose::Targets,
                    candidates: others.clone(),
                    optional: false,
                    least: 1,
                    count: 1,
                    any_number: false, obliged: None,
                };
                match cx.ask_anew(chooser, ask, false)? {
                    None => continue 'anew,
                    Some(Answer::Targets(chosen)) if chosen.len() == 1 && others.contains(&chosen[0]) => chosen[0],
                    Some(_) => others[0],
                }
            };
            changed[slot] = new;
            if let Some(player) = others_for.iter().find(|&&(t, _)| t == new).and_then(|&(_, player)| player) {
                players[slot] = Some(player);
                taken.push((new, player));
            }
        }
        break (at, item, (changed, players));
    };
    cx.st().change_item_targets(&mut item, &changed, &players);
    cx.st().stack_set(at, item);
    let any = changed.iter().any(|&t| t != Target::None);
    became_targets(cx, changed, &item);
    // The one an effect names, no player chose.
    if any && !matches!(new, NewTarget::This(_)) {
        targets_chosen(cx, &item);
    }
    Ok(())
}

/// Whether each of `options`, where the targets of slots for each opponent or player could go, can go somewhere at once: each for a
/// player of its own, to an object of its own, none of them `taken` (CR 115.7a, 115.7e). A target for no player is always free to.
fn all_for_others(options: &[Vec<(Target, Option<PlayerId>)>], taken: &[(Target, PlayerId)]) -> bool {
    let Some((first, rest)) = options.split_first() else { return true };
    if first.iter().all(|(_, player)| player.is_none()) {
        return all_for_others(rest, taken);
    }
    let free = |t: Target, p: PlayerId| !taken.iter().any(|&(other, held)| other == t || held == p);
    first.iter().any(|&(t, player)| player.is_some_and(|p| free(t, p) && all_for_others(rest, &[taken, &[(t, p)]].concat())))
}

/// "Change a target of target spell or ability to [object]" (CR 115.7b, 115.7a): one of the targets of the spell or ability on
/// the stack (a `Target::Object` spell or a `Target::Ability`) becomes `to`, if `to` is a legal target for it: legal for that
/// target's own instance of "target" as the item's controller and source would judge it, not already chosen for that instance
/// (CR 115.3), within its slot's total (CR 601.2c), and leaving every other target that was legal still legal (the
/// Spellskite rulings; CR 115.7e judges the final set). A target that already is `to` is not changed, and no other is changed
/// in its place. With more than one target that may be changed, `chooser` chooses which as this resolves; with none, nothing
/// happens - nor does it if `to` has left the battlefield. The division of a divided total stays as it was (CR 115.7f), and
/// `to` becomes a target (CR 115.10).
pub fn change_a_target_to(cx: &mut Cx, of: Target, to: ObjectId, chooser: PlayerId) -> R<()> {
    let Some(at) = named_on_stack(cx.s(), of) else { return Ok(()) };
    if !live(cx.s(), to) || !cx.s().obj(to).zone.is(ZoneKind::Battlefield) {
        return Ok(());
    }
    let mut item = cx.s().stack[at];
    let count = item.target_count as usize;
    // Its targets are judged as the spell or ability it is (CR 607.5).
    let asker = crate::resolve::item_targeting_asker(&*cx, &item);
    let new = Target::Object(to);
    let all = cx.s().targets(&item).to_vec();
    let spec_of = cx.s().spec_of(&item).to_vec();
    let mut players = cx.s().slot_players(&item);
    // The player `to` would be for as target `slot`, or none where it isn't legal there by itself.
    let as_target = |cx: &Cx, slot: usize| new_targets(cx, &asker, &item, &all, &players, &all[..slot], slot).into_iter().find(|&(t, _)| t == new);
    // Whether target `slot` of the item, its targets being `list`, is legal for its instance of "target", given the targets
    // before it.
    let legal = |cx: &Cx, list: &[Target], slot: usize| -> bool {
        let Some((spec, slot_player)) = crate::resolve::slot_spec(cx.cards(), cx.s(), &item, slot) else { return false };
        crate::targets::item_target_candidates(cx, &asker, &spec, &list[..slot], &item, slot_player).contains(&list[slot])
            && fits_together(&cx.reader(), &item, list, slot, &spec, list[slot])
    };
    let changeable: Vec<usize> = (0..count)
        .filter(|&slot| {
            let current = all[slot];
            if current == Target::None || current == new {
                return false;
            }
            // CR 115.3: not for an instance of "target" that already has it.
            if (0..count).any(|j| j != slot && spec_of[j] == spec_of[slot] && all[j] == new) {
                return false;
            }
            let mut changed = all.clone();
            changed[slot] = new;
            let fits = if players.get(slot).is_some_and(Option::is_some) { as_target(cx, slot).is_some() } else { legal(cx, &changed, slot) };
            fits && (slot + 1..count).all(|k| all[k] == Target::None || !legal(cx, &all, k) || legal(cx, &changed, k))
        })
        .collect();
    let candidates: Vec<Target> = changeable.iter().map(|&s| all[s]).collect();
    // The same object held by two instances of "target" (CR 115.3) is two different targets to change, which may do different
    // things (Spellskite's ruling, 2020-08-07): the choice is then of the instance, each named by its slot's text.
    let shared = candidates.iter().enumerate().any(|(i, t)| candidates[..i].contains(t));
    let slot = match changeable.as_slice() {
        [] => return Ok(()),
        [only] => *only,
        _ if shared => {
            const NTH: [&str; 6] = ["Its first target", "Its second target", "Its third target", "Its fourth target", "Its fifth target", "Its sixth target"];
            // A slot's text is the item's, shown in the words its targets are judged by (CR 612.1): a spell's own now, an
            // ability's as it was put on the stack (CR 113.7a, `item_text`). Printed in a game no text change has touched.
            let words = if !cx.s().text_changed {
                Words::NONE
            } else {
                crate::resolve::item_text(&item).map_or_else(|| cantrip_api::words(cx.cards(), cx.s(), item.object), |(_, words)| words)
            };
            let modes: Vec<Label> = changeable
                .iter()
                .map(|&slot| match crate::resolve::slot_spec(cx.cards(), cx.s(), &item, slot).map_or("", |(spec, _)| spec.label) {
                    // Named by its place, in a rule's words.
                    "" => Label::TargetSlot(NTH.get(slot).copied().unwrap_or("Another of its targets"), all[slot], item.ability.card, Words::NONE),
                    text => Label::TargetSlot(text, all[slot], item.ability.card, words),
                })
                .collect();
            let eligible = (0..modes.len() as u8).collect();
            let ask = RequestKind::ChooseModes { source: to, modes, eligible, count: 1, at_most: 0, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
            match cx.ask_anew(chooser, ask, false)? {
                None => return change_a_target_to(cx, of, to, chooser),
                Some(Answer::Modes(chosen)) => changeable[chosen.first().map_or(0, |&m| m as usize).min(changeable.len() - 1)],
                Some(_) => changeable[0],
            }
        }
        _ => {
            let ask = RequestKind::ChooseTarget { replacing: None, ability: None,
                label: "The target to change to this creature",
                slot_player: None,
                together: None,
                source: to,
                purpose: Purpose::ChangeTargetTo,
                candidates: candidates.clone(),
                optional: false,
                least: 1,
                count: 1,
                any_number: false, obliged: None,
            };
            match cx.ask_anew(chooser, ask, false)? {
                // What can be changed is worked out again, as in `change_target`.
                None => return change_a_target_to(cx, of, to, chooser),
                Some(Answer::Targets(chosen)) if chosen.len() == 1 => changeable[candidates.iter().position(|&t| t == chosen[0]).unwrap_or(0)],
                Some(_) => changeable[0],
            }
        }
    };
    if let Some((_, Some(player))) = as_target(cx, slot) {
        players[slot] = Some(player);
    }
    let mut changed = all;
    changed[slot] = new;
    cx.st().change_item_targets(&mut item, &changed, &players);
    cx.st().stack_set(at, item);
    became_targets(cx, [new], &item);
    Ok(())
}

/// "Reselect the targets at random" (Chef's Kiss, and its rulings): each target of the spell or ability on the stack that `of`
/// names is chosen anew at random (`Game::choose_at_random`) among those `allowed` takes that are legal for its instance of
/// "target", judged for the spell's or ability's own controller and source (CR 115.7a), with the targets before it already
/// reselected. The current target is one of them if it is legal and allowed; with none of them, it is left as it is even if it
/// is illegal, as where new targets are chosen (CR 115.7d). Nobody is asked. A divided total keeps its division (CR 115.7f).
pub fn reselect_targets_at_random(cx: &mut Cx, of: Target, allowed: &dyn Fn(&dyn Query, Target) -> bool) {
    let Some(at) = named_on_stack(cx.s(), of) else { return };
    let mut item = cx.s().stack[at];
    let asker = crate::resolve::item_targeting_asker(&*cx, &item);
    let all = cx.s().targets(&item).to_vec();
    let spec_of = cx.s().spec_of(&item).to_vec();
    let (mut changed, mut players) = (all.clone(), cx.s().slot_players(&item));
    for slot in 0..item.target_count as usize {
        if all[slot] == Target::None {
            continue;
        }
        let together = crate::resolve::slot_spec(cx.cards(), cx.s(), &item, slot).map(|(spec, _)| spec);
        let pool: Vec<(Target, Option<PlayerId>)> = new_targets(&*cx, &asker, &item, &changed, &players, &changed[..slot], slot)
            .into_iter()
            // One instance of "target" can't have it twice (CR 115.3).
            .filter(|&(t, _)| !(0..changed.len()).any(|other| other != slot && spec_of[other] == spec_of[slot] && changed[other] == t))
            .filter(|&(t, _)| allowed(&*cx, t) && together.is_none_or(|spec| fits_together(&cx.reader(), &item, &changed, slot, &spec, t)))
            .collect();
        if !pool.is_empty() {
            let (to, player) = pool[cantrip_api::Game::choose_at_random(cx, pool.len())];
            changed[slot] = to;
            if player.is_some() {
                players[slot] = player;
            }
        }
    }
    cx.st().change_item_targets(&mut item, &changed, &players);
    cx.st().stack_set(at, item);
    let new: Vec<Target> = all.iter().zip(changed).filter(|(old, new)| **old != *new).map(|(_, new)| new).collect();
    became_targets(cx, new, &item);
}

/// A spell changes controllers on the stack (CR 112.2): only who controls it moves, so it resolves for its new controller
/// and "you" in it means them. Nothing it was cast with changes.
pub fn change_spell_controller(cx: &mut Cx, spell: ObjectId, player: PlayerId) {
    let Some(at) = cx.s().stack.iter().position(|i| i.kind == StackKind::Spell && i.object == spell) else {
        return;
    };
    let mut item = cx.s().stack[at];
    if item.controller == player || cx.s().player(player).lost {
        return;
    }
    item.controller = player;
    cx.st().stack_set(at, item);
    cx.st().update_obj(spell, |o| o.controller = player);
    // A "for as long as [its caster] controls it" ends the moment they don't (CR 611.2b: suspend's haste, CR 702.62a), not
    // only when the state-based actions are next checked.
    settle_at_once(cx);
    cx.state_changed();
}

/// A spell on the stack is exiled instead of put into its owner's graveyard as it leaves the stack (CR 614.1a): the
/// replacement of that move is added on its stack item (`StackItem::exile_instead`) to any it is already subject to - each
/// is its own effect, and its controller chooses which applies as it leaves (CR 616.1).
pub fn set_spell_exile_instead(cx: &mut Cx, spell: ObjectId, instead: ExileInstead) {
    let Some(at) = cx.s().stack.iter().position(|i| i.kind == StackKind::Spell && i.object == spell) else {
        return;
    };
    let mut item = cx.s().stack[at];
    item.exile_instead = item.exile_instead.with(instead);
    cx.st().stack_set(at, item);
}

/// A copy of a permanent spell resolves (CR 707.10f): the copy is put onto the battlefield as a token that is a copy of
/// the spell's permanent - face down where the spell is, a copy of a card cast by its morph or disguise (CR 707.12, 708.4).
/// An Aura token enters attached to what the spell targeted (CR 303.4f, 608.3b, 707.10c); the copy itself ceases to exist on
/// the stack (CR 707.10a).
pub fn resolve_copy_as_token(cx: &mut Cx, item: &StackItem, at: usize) -> R<()> {
    let spell = cx.s().obj(item.object).clone();
    let copiable = cantrip_api::Query::copiable_values(&*cx, item.object);
    cx.st().stack_remove(at);
    cease_to_exist(cx, Zone::STACK, item.object);
    // A copy of a Room spell keeps the choice of door and the characteristics of both (CR 709.5b); the token it becomes is a
    // Room that enters with that door unlocked (CR 709.5d, 707.10f, `HandedOn`). Its copiable values are the
    // whole card's, with the exceptions the spell's had (CR 707.9b, 707.10): the door it was cast as is only the face it was
    // on the stack. A bestowed one's are its card's, and it is still bestowed (CR 702.103c, `HandedOn`).
    // A copy of a double-faced spell is double-faced, with the face up that the spell had, and so is its token (CR 707.10g):
    // its copiable values name its faces (`Copiable::faces`), which the creation makes the token of (`token_faces`).
    let values = match spell.copy {
        _ if copiable.faces().is_some() || spell_door(cx.cards(), &spell) != 0 => copiable,
        Some(copy) => copy,
        None => Copiable::of(spell.card),
    };
    // Its words are its copiable values' (CR 707.2); a text change an effect made to the spell is one of the effects the token
    // keeps (CR 400.7a, `token_entries`), applied once, on top.
    let words = if values.has_exceptions() { Words::NONE } else { values.words };
    let copy = if values.has_exceptions() || values.faces().is_some() { Some(values) } else { None };
    // A copy keeps the alternative cost paid for the original (CR 707.10): a copy of a spell cast for sneak becomes a token
    // that enters tapped and attacking what the original's returned creature attacked (CR 702.190b), unless the rules keep
    // it out of combat (`enter_attacking`, CR 506.3b: its controller is not the attacking player).
    let attacking = item.attacking;
    // The spell becomes the token as the token is made, before its entry is worked out (CR 707.10f, `token_entries`):
    // what the copy was cast for, which a copy copies, is found through the copy's `Copied` event (`sneak::was_cast_for_sneak`).
    // What spells and abilities did to the permanent spell (Spider-Verse's haste for the copy it makes) went on to the token as
    // it was made, to judge it with as it entered (CR 400.7a, 614.12).
    create_tokens_worded(cx, &[(values.card, item.controller)], attacking, copy, &[], words, Some(item), attacking.then_some(item.subject))?;
    Ok(())
}

/// Draws a card (CR 121): from an empty library, nothing is drawn and the player will lose (CR 704.5b).
pub fn draw(cx: &mut Cx, player: PlayerId) {
    let _ = draw_with_receipt(cx, player);
}

/// The original draw's identity, never the cards a replacement draws (CR 121.6c).
fn draw_with_receipt(cx: &mut Cx, player: PlayerId) -> Option<ObjectId> {
    // CR 121.2b, 614.17c: a card the player can't draw is not drawn, and no replacement effect replaces the draw that can't
    // happen (Spirit of the Labyrinth's ruling), so neither does a player who can't draw from an empty library lose for it.
    // Nor does a player who has left the game draw (CR 800.4a): Words of Wind does nothing instead of it.
    if !cx.s().in_game(player) || crate::static_rules::cant_draw(&*cx, cx.cards(), player, 1) {
        return None;
    }
    // CR 121.6: a replacement applies even with no cards in the library to draw.
    if replace::draw_replaced(cx, player) {
        if !cx.s().is_over() {
            cx.record(Event::WouldHaveDrawn { player });
        }
        return None;
    }
    // The top card: a token put into the library is no card (CR 108.2b), and a library holding only tokens has no cards
    // in it to draw (CR 121.4).
    let Some(top) = cx.s().library_top(player) else {
        cx.st().update_player(player, |p| p.drew_from_empty = true);
        cx.record(Event::WouldHaveDrawn { player });
        return None;
    };
    let card = move_to_for(cx, top, Zone::hand(player), ZoneReason::Draw);
    // "The chosen player reveals each card they draw" (CR 701.20a): Booby Trap. Revealed as it is drawn, so before any trigger.
    if cx.s().obj(card).zone == Zone::hand(player) && crate::permissions::reveals_cards_drawn(&*cx, cx.cards(), player) {
        cx.emit(Event::Revealed { player, card });
    }
    // Miracle (CR 702.94a): "you may reveal this card from your hand as you draw it" if it is the first card drawn this
    // turn, before anything else happens; only if it is revealed does the linked ability trigger. The window is the
    // drawing player's alone, so nobody else learns of a "no". The card has its own miracle and any a permanent gives
    // cards in its controller's hand (Lorehold, the Historian); with more than one, the player says which it is revealed
    // with, and only that one's linked ability triggers (CR 607.5).
    if cx.s().turn.number > 0 && cx.s().obj(card).zone == Zone::hand(player) {
        let miracles = crate::static_rules::miracles(&*cx, cx.cards(), card);
        if let Some(&first) = miracles.first()
            && crate::loops::settled_read(cx, |h| h.drawn(player) == 0, |&first| !first)
            && matches!(cx.ask_core(player, RequestKind::May { source: card, purpose: Purpose::RevealForMiracle(only_miracle(cx, card, &miracles)) }, false), Ok(Answer::Yes))
            && let Some(miracle) = which_miracle(cx, player, card, &miracles, first)
            && cx.s().obj(card).zone == Zone::hand(player)
        {
            cx.emit(Event::Revealed { player, card });
            let ability = AbilityRef::miracle(cx.s().obj(card).card);
            cx.st().trigger_push(PendingTrigger { chosen: None, cause: None, serial: 0, event_amount: None,
                source: card,
                ability,
                controller: player,
                subject: Target::None,
                data: miracle.data(),
                members: cantrip_state::Span::default(),
                count: None,
                since: None,
                acquired: Acquired::OWN,
                instance: Acquired::OWN,
                words: None,
            });
        }
    }
    reveal_first_draw(cx, player, card);
    cx.emit(Event::Drew { player, card });
    Some(card)
}

/// "Reveal the first card you draw each turn" (CR 121.2, 701.20a, `PlayRule::RevealFirstDraw`): `card`, just drawn, is
/// revealed as it is drawn if it is the player's first this turn and a permanent of theirs says so - once, however many do.
/// "You may reveal" it (`PlayRule::MayRevealFirstDraw`) is asked of the player alone, who has seen the card, once for each
/// permanent that says so, whether or not the card is revealed already: it may be revealed again (CR 701.20c), and an
/// ability about revealing it "this way" counts only what its own permanent's rule did (CR 607.2h). Each yes is in the
/// history as `Event::Revealed` and then as that rule's `Event::Done`. The history doesn't have this draw yet
/// (`Event::Drew` follows).
fn reveal_first_draw(cx: &mut Cx, player: PlayerId, card: ObjectId) {
    static MAY_REVEAL: Question = Question::new("Reveal", "reveal the card you drew?", "", "Reveal it", "Keep it hidden").no_default();
    if cx.s().turn.number == 0 || cx.s().obj(card).zone != Zone::hand(player) {
        return;
    }
    let (mut says, mut may) = (false, Vec::new());
    crate::permissions::each_play_rule_named(&*cx, cx.cards(), player, |source, ability, rule| match rule {
        PlayRule::RevealFirstDraw => says = true,
        PlayRule::MayRevealFirstDraw => may.push((source, ability)),
        _ => {}
    });
    if (!says && may.is_empty()) || !crate::loops::settled_read(cx, |h| h.drawn(player) == 0, |&first| !first) {
        return;
    }
    if says {
        cx.emit(Event::Revealed { player, card });
    }
    for (source, ability) in may {
        let Ok(answer) = cx.ask_core(player, RequestKind::May { source, purpose: Purpose::Ask(&MAY_REVEAL) }, false) else { return };
        if answer == Answer::Yes && cx.s().obj(card).zone == Zone::hand(player) {
            cx.emit(Event::Revealed { player, card });
            cx.emit(Event::Done { source, ability, player });
        }
    }
}

/// A card's miracle ability, named for the question whether to reveal it, when it has only one (CR 702.94a).
fn only_miracle(cx: &Cx, card: ObjectId, miracles: &[cantrip_api::Miracle]) -> Option<MiracleOf> {
    match miracles {
        [one] => Some(one.of(cx.s().obj(card).card)),
        _ => None,
    }
}

/// The miracle ability a card being revealed as it is drawn is revealed with (CR 702.94a, 607.5): its only one, or the one
/// its player chooses.
fn which_miracle(cx: &mut Cx, player: PlayerId, card: ObjectId, miracles: &[cantrip_api::Miracle], first: cantrip_api::Miracle) -> Option<cantrip_api::Miracle> {
    if miracles.len() == 1 {
        return Some(first);
    }
    let own = cx.s().obj(card).card;
    let ask = RequestKind::ChooseModes {
        source: card,
        modes: miracles.iter().map(|m| Label::Miracle(m.of(own))).collect(),
        eligible: (0..miracles.len() as u8).collect(),
        count: 1,
        at_most: 0,
        affordable: Vec::new(),
        additional_cost: false,
        repeat: false,
        pawprints: Vec::new(),
    };
    match cx.ask_core(player, ask, false) {
        Ok(Answer::Modes(chosen)) => chosen.first().and_then(|&i| miracles.get(i as usize)).copied(),
        _ => None,
    }
}

/// An instruction to draw `count` cards (CR 121.2): effects that change how many apply first (CR 121.2a), before any
/// of the individual draws, which are then made one at a time.
pub fn draw_cards(cx: &mut Cx, player: PlayerId, count: u32) {
    let _ = draw_cards_receipted::<false>(cx, player, count);
}

/// CR 121.6c: Sindbad and Fa'adiyah Seer act only on their own unreplaced draws.
pub fn draw_cards_with_receipt(cx: &mut Cx, player: PlayerId, count: u32) -> Vec<ObjectId> {
    draw_cards_receipted::<true>(cx, player, count)
}

fn draw_cards_receipted<const RECEIPT: bool>(cx: &mut Cx, player: PlayerId, count: u32) -> Vec<ObjectId> {
    // A run going on past a question it could not stop at is thrown away from that question (`Cx::past_its_question`): it
    // makes no draws, which are the 2^K K "draw two cards instead" make of one, each asking (#3451). Nor is any made once
    // the game has ended, which it does at once (CR 104.1): Laboratory Maniac's win instead of the first of Mathemagics's
    // 2^X draws ends them. Nor does an effect change how many a player who has left the game draws: none.
    if cx.s().is_over() || !cx.s().in_game(player) || cx.past_its_question() {
        return Vec::new();
    }
    let (count, replaced) = if RECEIPT {
        replace::draw_count_with_receipt(cx, player, count)
    } else {
        (replace::draw_count(cx, player, count), false)
    };
    let mut cards = Vec::new();
    for n in 0..count {
        if cx.s().is_over() || cx.past_its_question() {
            break;
        }
        // Cards are drawn one at a time (CR 121.2): what a draw changed with no event (a replacement effect used up) is a
        // point of the game the state triggers see before the next.
        if n > 0 {
            // CR 121.4: with the library empty and the attempt already made, and no effect to replace or forbid a draw but
            // ones that only make more draws of it, each draw left only repeats it - an instruction for 2^32 or more cards
            // (Mathemagics) ends here, and so do the 2^K draws K "draw two cards instead" make of one.
            if replace::draws_only_repeat_an_attempt_from_an_empty_library(cx, player) {
                break;
            }
            cx.judge_if_due();
        }
        let card = draw_with_receipt(cx, player);
        if RECEIPT && !replaced {
            cards.extend(card);
        }
    }
    cards
}

/// `permanent` adapts (CR 701.46a): whether an effect has it do so as though it had no +1/+1 counters on it, which every such effect
/// on it does for this time and is used up by (`Game::begin_to_adapt`).
pub fn begin_to_adapt(cx: &mut Cx, permanent: ObjectId) -> bool {
    let about_this = |e: &ContinuousEffect| e.kind == EffectKind::AdaptsAsThoughNoCounters && e.affected == permanent;
    if !cx.s().effects.iter().any(about_this) {
        return false;
    }
    let keep: Vec<bool> = cx.s().effects.iter().map(|e| !about_this(e)).collect();
    cx.st().effects_keep(&keep);
    // An effect that ends changes the game with no event (CR 603.8).
    cx.state_changed();
    true
}

pub fn discard(cx: &mut Cx, card: ObjectId) {
    discard_together(cx, &[card]);
}

/// Discards cards together (CR 701.9).
pub fn discard_together(cx: &mut Cx, cards: &[ObjectId]) -> Vec<ObjectId> {
    discard_paying(cx, cards, &[])
}

/// `discard_together`, the cards among them in `paying` discarded to pay a cost that specifies a characteristic of them (CR
/// 118.12): no replacement that would put one into a hidden zone unrevealed is offered for it (CR 701.9c,
/// `ZoneChange::pays_characteristic`).
pub fn discard_paying(cx: &mut Cx, cards: &[ObjectId], paying: &[ObjectId]) -> Vec<ObjectId> {
    discard_moving(cx, cards, paying, false)
}

/// `discard_together` for cards the instruction discarding them revealed ("target opponent reveals their hand. You choose a
/// card from it. That player discards that card"): a card stays revealed through the parts of the effect it is relevant to
/// (CR 701.20a), its discard among them, so one a replacement puts into a hand or a library instead goes there seen by all
/// (CR 603.10a), its characteristics known (CR 701.9c applies only to a card put there without being revealed).
pub fn discard_revealed(cx: &mut Cx, cards: &[ObjectId]) -> Vec<ObjectId> {
    discard_moving(cx, cards, &[], true)
}

/// `discard_together` for cards an instruction or a cost has discarded at random (CR 701.9b), which each card's event says;
/// `revealed` when the instruction revealed them first, as `discard_revealed`.
pub fn discard_at_random(cx: &mut Cx, cards: &[ObjectId], revealed: bool) -> Vec<ObjectId> {
    let (new, mut events) = discard_events(cx, cards, &[], revealed);
    for event in &mut events {
        if let Event::Discarded { at_random, .. } = event {
            *at_random = true;
        }
    }
    cx.emit_batch(&events, None);
    new
}

/// `player` cycles `card` (CR 702.29c): discards it to pay the cost of a cycling ability (`ActivatedDef::cycling`). The
/// discard's batch announces both, each naming the card where it went (CR 400.7) - in its graveyard, or wherever a
/// replacement put it - so "when you cycle this card" triggers from that zone (CR 702.29c), "whenever you cycle or discard
/// a card" sees one batch (CR 702.29d), and a card put into a hidden zone unrevealed has nothing of its own trigger (CR
/// 701.9c, `Event::Discarded::undefined`).
pub fn cycle(cx: &mut Cx, player: PlayerId, card: ObjectId) {
    let mut moves = discard_moves(cx, &[card], &[], false);
    for m in &mut moves {
        m.cycled = true;
    }
    let (new, mut events) = make_discard(cx, &moves);
    events.extend(new.iter().map(|&card| Event::Cycled { card, player }));
    cx.emit_batch(&events, None);
}

/// The discard of `discard_paying` and `discard_revealed`: each move marked as paying a characteristic or as revealed.
fn discard_moving(cx: &mut Cx, cards: &[ObjectId], paying: &[ObjectId], revealed: bool) -> Vec<ObjectId> {
    let (new, events) = discard_events(cx, cards, paying, revealed);
    cx.emit_batch(&events, None);
    new
}

/// Moves the cards of `discard_moving`, and returns what they became with the discard's events, to be announced as one
/// batch.
fn discard_events(cx: &mut Cx, cards: &[ObjectId], paying: &[ObjectId], revealed: bool) -> (Vec<ObjectId>, Vec<Event>) {
    let moves = discard_moves(cx, cards, paying, revealed);
    make_discard(cx, &moves)
}

/// Makes the `moves` of a discard (`discard_moves`), for `discard_events` and `cycle`.
fn make_discard(cx: &mut Cx, moves: &[Moving]) -> (Vec<ObjectId>, Vec<Event>) {
    let (new, seen) = move_together_seen(cx, moves, ZoneReason::Discard);
    (new, discarded_events(cx, moves, &seen))
}

/// The moves of a discard: each card still the card it was (CR 400.7) to its owner's graveyard - but one an opponent's spell
/// or ability can't make its owner discard, which stays where it is (CR 101.2).
fn discard_moves(cx: &Cx, cards: &[ObjectId], paying: &[ObjectId], revealed: bool) -> Vec<Moving> {
    let causer = cx.effect_controller();
    cards
        .iter()
        .filter(|&&c| live(cx.s(), c))
        .filter(|&&c| causer.is_none_or(|by| cantrip_api::may_cause(cx, by, cx.s().obj(c).owner, cantrip_api::CauseKind::Discard)))
        .map(|&c| Moving {
            reason: Some(ZoneReason::Discard),
            pays_characteristic: paying.contains(&c),
            revealed,
            ..Moving::to(c, Zone::graveyard(cx.s().obj(c).owner))
        })
        .collect()
}

/// The discard's own events once its `moves` are made: one for each card discarded, naming it where it went (CR 400.7),
/// announced as one batch, so that "whenever you discard one or more cards" sees the discard once (CR 603.2c). A card a
/// replacement put into a hidden zone instead of its owner's graveyard (Library of Leng), and not revealed as it went (not
/// `seen`: Wheel of Sun and Moon reveals it), has every characteristic undefined (CR 701.9c): the event says so, for the
/// history and every ability that reads it.
fn discarded_events(cx: &Cx, moves: &[Moving], seen: &[ObjectId]) -> Vec<Event> {
    let mut events: Vec<Event> = Vec::with_capacity(moves.len());
    for m in moves {
        // A card the moves left where it was (one a replacement had do nothing instead) became nothing; one named twice moved
        // once.
        let Some(card) = cx.s().obj(m.id).became else { continue };
        if events.iter().any(|e| matches!(e, Event::Discarded { card: c, .. } if *c == card)) {
            continue;
        }
        let undefined = !seen.contains(&m.id) && matches!(cx.s().obj(card).zone.kind(), ZoneKind::Hand | ZoneKind::Library);
        events.push(Event::Discarded { player: cx.s().obj(card).owner, card, undefined, at_random: false });
    }
    events
}

/// Mills (CR 701.17): the top cards together, top first, so the second card milled ends up above the first unless their
/// owner arranges them otherwise (CR 404.3, `arrange_graveyards`).
pub fn mill(cx: &mut Cx, player: PlayerId, count: u32) -> Vec<ObjectId> {
    mill_together(cx, &[(player, count)]).cards
}

/// Mills as `mill` does, with the number the instruction became once the effects that change it applied (CR 614.1a).
pub fn mill_result(cx: &mut Cx, player: PlayerId, count: u32) -> MillResult {
    let count = replace::mill_count(cx, player, count);
    mill_counted(cx, &[(player, count)])
}

/// Several players mill at once (CR 701.17, 101.4): "each player mills", "any number of target players each mill". Every
/// count is read before any card moves - the caller works them out first - and all the cards move in one simultaneous
/// zone change, announced as one event, so "whenever one or more cards are milled" sees one action (CR 603.2c). Each
/// player's cards are their library's top cards, top first. The effects that change how many a player mills apply to
/// each player's number first (CR 614.1a, `replace::mill_count`), in turn order and every number before any card moves; a player mills as
/// many as their library holds (CR 701.17b).
pub fn mill_together(cx: &mut Cx, mills: &[(PlayerId, u32)]) -> MillResult {
    let order = replace::in_turn_order(cx, mills.iter().map(|m| m.0));
    let mut counts = mills.to_vec();
    cx.at_once(|cx| {
        for n in 0..counts.len() {
            let (player, count) = &mut counts[order.as_ref().map_or(n, |order| order[n])];
            *count = replace::mill_count(cx, *player, *count);
        }
    });
    mill_counted(cx, &counts)
}

/// The mill itself, each number already replaced: every card milled, wherever replacement effects sent it - replacing where it goes
/// doesn't stop it from being milled (the owner's ruling, 2026-12-29) - and those of them that what does something with a milled card
/// finds, in a public zone (CR 701.17c, 400.2): a graveyard, or where replacement effects sent them instead: exile, the command zone
/// (CR 903.9b).
fn mill_counted(cx: &mut Cx, counts: &[(PlayerId, u32)]) -> MillResult {
    let mut moves: Vec<Moving> = Vec::new();
    for &(player, count) in counts {
        // The top cards, a token there being none (CR 108.2b).
        moves.extend(cx.s().library_cards(player).take(count as usize).map(|c| Moving::to(c, Zone::graveyard(player))));
    }
    let milled = move_together(cx, &moves, ZoneReason::Mill);
    let cards = milled.iter().copied().filter(|&n| !cx.s().obj(n).zone.kind().is_hidden()).collect();
    MillResult { milled, cards, count: counts.iter().map(|&(_, count)| count).sum() }
}

/// Deals damage (CR 120): marked on a creature, removed as loyalty from a planeswalker, lost as life by a player.
/// Protection prevents damage from sources of its colors (CR 702.16e).
pub fn damage(cx: &mut Cx, source: ObjectId, target: Target, amount: u32, combat: bool) -> u32 {
    cx.instruction(|cx| damage_batch(cx, &[(source, target, amount)], combat).0.remove(0).amount, |_| true)
}

/// Damage's final recipients and actual excess (CR 120.10), not the amount proposed before prevention or redirection.
pub fn damage_result(cx: &mut Cx, source: ObjectId, target: Target, amount: u32, combat: bool) -> DamageResult {
    damage_together_result(cx, &[(source, target, amount)], combat)
}

/// `damage_together`, telling what each recipient was dealt by all of `hits`, each recipient once. What a replacement effect added
/// from another source (Eye for an Eye) is not theirs, but was dealt at the same time, so it counts toward lethal damage first
/// (CR 120.4a, `DamageRecipient::excess_of`).
fn damage_together_result(cx: &mut Cx, hits: &[(ObjectId, Target, u32)], combat: bool) -> DamageResult {
    cx.instruction(|cx| {
        let (outcomes, events, batch) = damage_batch(cx, hits, combat);
        let mut dealt: Vec<DamageTo> = Vec::new();
        let parts: Vec<(usize, u32)> = outcomes.into_iter().flat_map(|o| o.parts).collect();
        for &(at, amount) in &parts {
            let Event::Damage { target, kind, .. } = events[at] else { unreachable!("the original assignment's damage") };
            let to = match dealt.iter().position(|to| to.target == target) {
                Some(i) => &mut dealt[i],
                None => {
                    dealt.push(DamageTo { target, amount: 0, excess: 0, creature: kind.dealt_to_creature() });
                    dealt.last_mut().expect("just pushed")
                }
            };
            to.amount += amount;
        }
        for to in &mut dealt {
            let Target::Object(id) = to.target else { continue };
            let recipient = batch.dealt.iter().find(|r| r.object == id).expect("a permanent dealt damage is a recipient of the event");
            // Whether any of what others dealt it was from deathtouch: any is lethal damage already.
            let touched = || events.iter().enumerate().any(|(at, event)| {
                let theirs: u32 = parts.iter().filter(|part| part.0 == at).map(|part| part.1).sum();
                matches!(*event, Event::Damage { target, amount, known, .. }
                    if target == to.target && amount > theirs && cx.s().last_known[known as usize].keywords.has(Keyword::Deathtouch))
            });
            to.excess = recipient.excess_of(to.amount, touched);
        }
        DamageResult { dealt }
    }, |_| true)
}

/// Deals damage to several recipients at once (CR 120.2, 603.2c): announced as one batch, as combat damage is. How much
/// each was dealt, in order.
pub fn damage_together(cx: &mut Cx, hits: &[(ObjectId, Target, u32)]) -> Vec<u32> {
    cx.instruction(|cx| damage_together_event(cx, hits), |_| true)
}

fn damage_together_event(cx: &mut Cx, hits: &[(ObjectId, Target, u32)]) -> Vec<u32> {
    damage_batch(cx, hits, false).0.into_iter().map(|r| r.amount).collect()
}

/// Forms every original and replacement-introduced component before processing
/// any damage into results (CR 120.4b-d). Combat and spells share this procedure.
/// Each original assignment retains its own return value; added components are
/// announced in the same batch, with their own source and damage characteristics.
/// `parts`: the events that dealt an assignment's damage, by index, and how much of each is its own.
pub(crate) struct DamageOutcome { pub amount: u32, pub parts: Vec<(usize, u32)> }

pub(crate) fn damage_batch(cx: &mut Cx, hits: &[(ObjectId, Target, u32)], combat: bool) -> (Vec<DamageOutcome>, Vec<Event>, DamageBatch) {
    // CR 120.8: zero damage is not an event, and none can be dealt to an object that is not a battle, a creature or a
    // planeswalker (CR 120.1a), as a target may no longer be after an earlier instruction. Remove both before snapshots,
    // replacement ordering or prevention, but retain one return slot per original assignment. The usual path allocates no filter.
    let deals = |cx: &Cx, &(_, target, amount): &(ObjectId, Target, u32)| amount != 0 && replace::damage_recipient(cx, target);
    if hits.iter().any(|hit| !deals(cx, hit)) {
        let dealing: Vec<bool> = hits.iter().map(|hit| deals(cx, hit)).collect();
        let nonzero: Vec<_> = hits.iter().zip(&dealing).filter(|&(_, &deals)| deals).map(|(&hit, _)| hit).collect();
        if nonzero.is_empty() {
            return (hits.iter().map(|_| DamageOutcome { amount: 0, parts: Vec::new() }).collect(), Vec::new(), DamageBatch::default());
        }
        let (results, events, batch) = damage_batch_nonzero(cx, &nonzero, combat);
        let mut results = results.into_iter();
        let restored = dealing.iter().map(|&deals| {
            if deals { results.next().expect("each damage assignment dealt has a result") }
            else { DamageOutcome { amount: 0, parts: Vec::new() } }
        }).collect();
        return (restored, events, batch);
    }
    damage_batch_nonzero(cx, hits, combat)
}

fn damage_batch_nonzero(cx: &mut Cx, hits: &[(ObjectId, Target, u32)], combat: bool) -> (Vec<DamageOutcome>, Vec<Event>, DamageBatch) {
    // What a player chose of the damage is known to the players asked about its results (CR 101.4b, 120.4).
    let (slots, events, batch) = cx.at_once(|cx| replace::event(cx, |cx| {
        // Once it is formed the damage is dealt (CR 120.4b): who concedes as its results are worked out leaves after that.
        let (slots, mut events, mut batch, dealt) = cx.one_event(|cx| {
            let (slots, mut events, mut batch) = damage_formed(cx, hits, combat);
            // What the effects that replaced some of it do instead happens with the rest of it, as one event (CR 614.6).
            let dealt = replace::more_with_the_event(cx) && {
                let start = cx.g.log.len();
                // It is all those effects' doing, and nothing of a resolving ability's own (`Cx::instructing`).
                let outer = std::mem::replace(&mut cx.g.check.replacement_callback, true);
                let happened = happen_at_once(cx, &[], Sorted::default(), Some((&mut events, &mut batch)), start);
                cx.g.check.replacement_callback = outer;
                if happened.is_err() {
                    // A question with no answer yet leaves the run to be redone with it.
                    replace::event_stopped(cx);
                }
                true
            };
            (slots, events, batch, dealt)
        });
        if !dealt {
            batch.finish(cx, &mut events);
        }
        (slots, events, batch)
    }));
    let results = slots.into_iter().map(|parts| DamageOutcome { amount: parts.iter().map(|&(_, amount)| amount).sum(), parts }).collect();
    (results, events, batch)
}

/// One damage event formed (CR 120.4a-b): every replacement and prevention effect applied, against the game as it is, and
/// what each assignment deals worked out - but nothing of it done to the game yet, nor announced: that is
/// `DamageBatch::finish`, given the events. For each original assignment, the events it dealt and how much of each.
fn damage_formed(cx: &mut Cx, hits: &[(ObjectId, Target, u32)], combat: bool) -> (Vec<Vec<(usize, u32)>>, Vec<Event>, DamageBatch) {
    let mut batch = DamageBatch::new(cx, hits);
    let proposed: Vec<_> = hits.iter().map(|&(source, target, amount)| DamageEvent { source, target, amount, combat, heal_marked: false, shielded: None }).collect();
    let parts = replace::damage_event(cx, &proposed, &mut batch.shielded);
    // Damage characteristics are those of the event before any of its results,
    // including a life-dependent infect rule or a source's changed controller.
    for part in &parts {
        if part.event.amount > 0 && let Target::Player(p) = part.event.target { batch.as_though_infect(cx, p); }
    }
    let viewed: Vec<_> = parts.into_iter().map(|part| { let view = damage_view(cx, &part.event); (part, view) }).collect();
    let mut slots = vec![Vec::new(); hits.len()];
    let mut events = Vec::new();
    for (part, view) in viewed {
        if let Some(event) = apply_damage_with(cx, part.event, view, &mut batch) {
            let mut attributed: Vec<(usize, u32)> = Vec::new();
            for (origin, amount) in part.origins {
                let amount = if amount > 0 { amount as u32 } else { 0 };
                if let Some(i) = origin && amount > 0 {
                    if let Some((_, n)) = attributed.iter_mut().find(|(origin, _)| *origin == i) {
                        *n += amount;
                    } else { attributed.push((i, amount)); }
                }
            }
            for (i, amount) in attributed { slots[i].push((events.len(), amount)); }
            events.push(event);
        }
    }
    (slots, events, batch)
}

/// Heals all damage marked on a permanent (CR 701.69a). A phased-out or new-zone object is not affected.
pub fn heal(cx: &mut Cx, permanent: ObjectId) {
    if !live(cx.s(), permanent)
        || !cx.s().obj(permanent).zone.is(ZoneKind::Battlefield)
        || cx.s().obj(permanent).zone.is(ZoneKind::PhasedOut)
    {
        return;
    }
    let object = cx.s().obj(permanent);
    if object.damage == 0 && !object.deathtouched {
        return;
    }
    cx.st().update_obj(permanent, |o| {
        o.damage = 0;
        o.deathtouched = false;
    });
    cx.state_changed();
}

/// The order in which the assignments of one simultaneous damage event (CR 120.2, 510.2) meet the prevention shields of
/// their recipients, as indices into `hits`: "If damage would be dealt to the shielded permanent or player by two or more
/// applicable sources at the same time, the player or the controller of the permanent chooses which damage the shield
/// prevents" (CR 615.7). For each recipient a shield would not cover in full, its player or controller chooses a source
/// whose damage the shield prevents first, then the next while some is left; the damage of the others is dealt normally
/// once it is used up. Everything else keeps its order. Players with such choices make them in APNAP order (CR 616.1).
#[cfg(test)]
pub fn order_for_shields(cx: &mut Cx, hits: &[(ObjectId, Target, u32)], combat: bool) -> Vec<usize> {
    let events: Vec<_> = hits.iter().map(|&(source, target, amount)| DamageEvent { source, target, amount, combat, heal_marked: false, shielded: None }).collect();
    order_for_shield_events(cx, &events)
}

#[cfg(test)]
pub(crate) fn order_for_shield_events(cx: &mut Cx, hits: &[DamageEvent]) -> Vec<usize> {
    let order: Vec<usize> = (0..hits.len())
        .filter(|&i| match hits[i].target {
            Target::Player(p) => cx.s().in_game(p),
            Target::Object(id) => !cantrip_state::departed(cx.s(), id),
            _ => true,
        })
        .collect();
    let mut plan = DamageSourceOrder { established: order.clone(), order };
    for player in cx.s().apnap() {
        damage_source_order(cx, hits, player, &mut plan);
    }
    plan.order
}

/// Indices whose relative order was chosen (or immaterial because all remaining damage was covered). An unasked suffix
/// may need a later choice if another prevention effect leaves more of the numbered shield available (CR 615.7).
pub(crate) struct DamageSourceOrder {
    pub order: Vec<usize>,
    pub established: Vec<usize>,
}
/// The source of `sources` whose damage `chooser` has the shields or redirections take first (CR 615.7). None while unanswered:
/// the run goes on with the first and is replayed with the answer (`Cx::ask_core`).
pub(crate) fn first_damage_source(cx: &mut Cx, chooser: PlayerId, shields: &replace::Shields, sources: Vec<ObjectId>) -> Option<ObjectId> {
    let ask = if shields.redirect {
        let first = Selection::new(Count::Exactly(1)).called("source whose damage is redirected first").by_rule();
        RequestKind::ChooseCards { source: shields.by, purpose: Purpose::Choose, cards: sources, rule: Box::new(first) }
    } else {
        RequestKind::choose_cards(shields.by, Purpose::PreventDamageFrom(shields.left), sources.clone(), sources, 1, false, "")
    };
    match cx.ask_told(chooser, ask) {
        Ok(Answer::Cards(c)) if c.len() == 1 => Some(c[0]),
        _ => None,
    }
}

/// `chooser`'s part of it (`order_for_shields`): for each recipient that is theirs, asked as their turn comes among the players
/// with something to choose about the event (CR 101.4, `replace::damage_event`).
pub(crate) fn damage_source_order(cx: &mut Cx, hits: &[DamageEvent], chooser: PlayerId, plan: &mut DamageSourceOrder) {
    let DamageSourceOrder { order, established } = plan;
    if hits.len() < 2 {
        return;
    }
    let mut recipients: Vec<Target> = Vec::new();
    for d in hits {
        let theirs = match d.target {
            Target::Player(p) => p == chooser && cx.s().in_game(p),
            Target::Object(id) => live(cx.s(), id) && cx.s().obj(id).zone.is(ZoneKind::Battlefield) && cx.s().obj(id).controller == chooser,
            _ => false,
        };
        if theirs && !recipients.contains(&d.target) {
            recipients.push(d.target);
        }
    }
    for to in recipients {
        // The assignments to it that a shield applies to, and what the shields have left between them.
        let mut shielded: Vec<usize> = Vec::new();
        let (mut by, mut left, mut redirect) = (ObjectId(0), 0u32, true);
        for (i, d) in hits.iter().enumerate() {
            let (target, amount) = (d.target, d.amount);
            if target != to || amount == 0 {
                continue;
            }
            if let Some(shields) = replace::shields(cx, d) {
                if shielded.is_empty() {
                    by = shields.by;
                }
                shielded.push(i);
                left = shields.left;
                redirect &= shields.redirect;
            }
        }
        // The amounts are as assigned; where a replacement effect may yet change them ("that much damage plus 1", or less),
        // the shield might not cover them after all, or have more left than they say, so the choice is asked whatever they
        // are, for as long as two or more sources are left. So it is where one of the shields is divided among several
        // recipients: how much of it this one gets is not chosen yet.
        let may_change = replace::damage_may_change(cx) || shielded.len() > 1 && replace::shield_divided(cx, hits);
        let exceeds = |rest: &[usize], mut remaining: u32| {
            for &i in rest {
                if hits[i].amount > remaining {
                    return true;
                }
                remaining -= hits[i].amount;
            }
            false
        };
        let mut rest = shielded.clone();
        let mut chosen = Vec::new();
        while may_change || (left > 0 && exceeds(&rest, left)) {
            let mut sources: Vec<ObjectId> = Vec::new();
            for &i in &rest {
                if !sources.contains(&hits[i].source) {
                    sources.push(hits[i].source);
                }
            }
            if sources.len() < 2 {
                break;
            }
            let first = first_damage_source(cx, chooser, &replace::Shields { by, left, redirect }, sources);
            let pick = rest.iter().position(|&i| Some(hits[i].source) == first).unwrap_or(0);
            let i = rest.remove(pick);
            left -= hits[i].amount.min(left);
            chosen.push(i);
        }
        if !may_change && left == 0 {
            let mut sources = Vec::new();
            for &i in &rest {
                if !sources.contains(&hits[i].source) {
                    sources.push(hits[i].source);
                }
            }
            if sources.len() > 1 {
                established.retain(|i| !rest.contains(i));
            }
        }
        if chosen.is_empty() {
            continue;
        }
        chosen.extend(rest);
        // The shielded assignments take their places in the order chosen.
        let mut slots: Vec<usize> = shielded
            .iter()
            .filter_map(|i| order.iter().position(|o| o == i))
            .collect();
        slots.sort_unstable();
        for (slot, i) in slots.into_iter().zip(chosen) {
            order[slot] = i;
        }
    }
}

/// The results of one damage event, prepared and not yet applied (`DamageBatch::prepare_results`, CR 120.4c): the changes
/// of life, and the counters.
struct DamageResults {
    changes: Vec<(PlayerId, i32, u32)>,
    counters: counters::Batch,
}

/// What one simultaneous damage event (CR 120.2, 510.2) has done so far, across its assignments.
#[derive(Default)]
pub struct DamageBatch {
    /// What it has dealt to each permanent, for an effect that heals the damage marked before the event (it must not
    /// heal the event's own).
    dealt: Vec<DamageRecipient>,
    /// The life lost to noninfect player damage (CR 120.3a), prepared only once all damage replacements have applied.
    /// Losses to one player are combined; gains remain distinct from them (CR 120.4c-d).
    life: Vec<(PlayerId, i64)>,
    /// What each source with lifelink has dealt, and who controls it: one life gain event per source, however many
    /// recipients it dealt damage to (CR 120.3f; Angel of Vitality's and Leyline of Hope's rulings).
    lifelink: Vec<(ObjectId, PlayerId, i64)>,
    /// For each player dealt damage in it, whether the damage is dealt as though its source had infect (Phyrexian Unlife's "as
    /// long as you have 0 or less life"): judged once, as the event begins for that player, since all of it is dealt at once
    /// (CR 120.2, 510.2) - a life total the event itself takes to 0 makes none of it poison.
    as_infect: Vec<(PlayerId, bool)>,
    /// Whether its damage is dealt as though every source had wither (Everlasting Torment), judged once, as the event begins, the
    /// first time a creature is dealt damage in it: all of it is dealt at once (CR 120.2, 510.2).
    as_wither: Option<bool>,
    /// The permanent and player counters damage produces (CR 120.3b, 120.3d, 120.3g): what one player puts on one recipient,
    /// one placement however many sources' damage it is of (`counters::Batch::push`).
    /// The shared counter batch prepares them alongside this damage's life results and applies them only afterward.
    counters: counters::Batch,
    /// The permanents whose shield counter has applied to this event (CR 122.1c): one replacement for the simultaneous event
    /// (CR 120.4), so a second assignment of damage to the same permanent is prevented as well, and no second counter is removed.
    shielded: Vec<ObjectId>,
}

/// A recipient's state before this damage event, and the damage actually dealt in it. Shared with the marked-damage
/// accounting used by prevention, rather than an independent record of past damage (CR 120.10).
struct DamageRecipient {
    object: ObjectId,
    marked: u32,
    heal_marked: bool,
    touched: bool,
    loyalty: u32,
    defense: u32,
    amount: u32,
    creature_toughness: Option<u32>,
    prior_marked: u32,
    other_lethal: Option<u32>,
    deathtouch: bool,
}

impl DamageRecipient {
    fn excess(&self) -> u32 {
        let creature = self.creature_toughness.map(|toughness| {
            let lethal = toughness - self.prior_marked.min(toughness);
            if self.deathtouch { lethal.min(1) } else { lethal }
        });
        let lethal = creature.into_iter().chain(self.other_lethal).min();
        lethal.map_or(0, |lethal| self.amount - lethal.min(self.amount))
    }

    /// The excess of `amount` of the event's damage to it, what the rest of the event dealt it counted toward lethal damage first
    /// (CR 120.4a); `touched`: whether any of the rest was from deathtouch.
    fn excess_of(&self, amount: u32, touched: impl Fn() -> bool) -> u32 {
        let others = self.amount - amount;
        if others == 0 {
            return self.excess();
        }
        let creature = self.creature_toughness.map(|toughness| {
            let left = toughness.saturating_sub(self.prior_marked).saturating_sub(others);
            // Any damage from deathtouch is lethal: the others' if theirs was, else the first of `amount`.
            if !self.deathtouch { left } else if touched() { 0 } else { left.min(1) }
        });
        let lethal = creature.into_iter().chain(self.other_lethal.map(|lethal| lethal.saturating_sub(others))).min();
        lethal.map_or(0, |lethal| amount - lethal.min(amount))
    }
}

impl DamageBatch {
    #[cfg(test)]
    pub(crate) fn snapshot_count(&self) -> usize { self.dealt.len() }

    /// Read every possible recipient before any assignment changes the state (CR 120.10). For example, damage to a
    /// player can change Serra Ascendant's toughness before the next assignment reaches that creature. Redirection
    /// can choose a recipient absent from `hits`, so active replacement effects require the whole battlefield.
    pub fn new(cx: &Cx, hits: &[(ObjectId, Target, u32)]) -> Self {
        let mut batch = Self::default();
        if hits.len() < 2 {
            return batch;
        }
        let objects: Vec<ObjectId> = if replace::possible(cx, None) {
            cx.s().battlefield().to_vec()
        } else {
            let mut objects = Vec::new();
            for &(_, target, amount) in hits {
                if let Target::Object(id) = target
                    && amount > 0 && live(cx.s(), id) && cx.s().obj(id).zone.is(ZoneKind::Battlefield)
                    && !objects.contains(&id)
                {
                    objects.push(id);
                }
            }
            objects
        };
        for id in objects {
            let chars = layers::chars(cx.cards(), cx.s(), &cx.g.log, id);
            batch.snapshot(cx, id, &chars);
        }
        batch
    }

    fn snapshot(&mut self, cx: &Cx, id: ObjectId, chars: &Chars) -> usize {
        let obj = cx.s().obj(id);
        let creature_toughness = chars.is(CardType::Creature).then(|| crate::static_rules::lethal_damage_to(cx, id, chars).max(0) as u32);
        let other_lethal = [
            chars.is(CardType::Planeswalker).then(|| obj.counters(CounterKind::Loyalty).max(0) as u32),
            chars.is(CardType::Battle).then(|| obj.counters(CounterKind::Defense).max(0) as u32),
        ].into_iter().flatten().min();
        self.dealt.push(DamageRecipient {
            object: id, marked: 0, heal_marked: false, touched: false, loyalty: 0, defense: 0, amount: 0,
            creature_toughness, prior_marked: obj.damage, other_lethal, deathtouch: false,
        });
        self.dealt.len() - 1
    }

    /// Whether this event's damage to `player` is dealt as though its source had infect (CR 702.90b): asked of the static
    /// abilities the first time the event deals `player` damage, before it changes their life.
    fn as_though_infect(&mut self, cx: &Cx, player: PlayerId) -> bool {
        if let Some(&(_, infect)) = self.as_infect.iter().find(|(p, _)| *p == player) {
            return infect;
        }
        let infect = crate::static_rules::damage_as_though_infect(cx, cx.cards(), player);
        self.as_infect.push((player, infect));
        infect
    }

    /// Whether this event's damage is dealt as though its source had wither (CR 702.80a): asked of the static abilities the first
    /// time the event deals a creature damage from a source without infect or wither, before anything of the event is done.
    fn as_though_wither(&mut self, cx: &Cx) -> bool {
        *self.as_wither.get_or_insert_with(|| crate::static_rules::damage_as_though_wither(cx, cx.cards()))
    }

    /// Finish and announce one damage event. First finalize the actual damage and collect its triggers (CR 120.4b),
    /// before any result-choice suspension can remove their sources or change their controllers (CR 603.3a).
    /// Then prepare every result in one APNAP pass (CR 120.4c, 616.1), with one loss per player but one lifelink gain
    /// per source (CR 119.9-10, 702.15e), and one gain per prevention effect that gains the damage it prevented (CR 120.4's
    /// example); a player's life results are replaced together, as one event's. No original result applies until all its
    /// replacements are prepared.
    /// Finally apply and record the results, collecting only their triggers then (CR 120.4d, 603.2c); the already
    /// recorded dealt-damage events are neither recorded nor collected twice.
    pub fn finish(&mut self, cx: &mut Cx, events: &mut Vec<Event>) {
        let Some(gains) = self.dealt_events(cx, events) else { return };
        // Actual damage is already dealt at CR 120.4b: record the entire simultaneous damage before looking for
        // triggers, so history-dependent continuous effects see it (CR 603.10, 611.3a). Result records still wait.
        // Both trigger phases keep the boundary from before this instruction.
        let start = cx.record_batch(events);
        let damage_count = events.len();
        if damage_count > 0 {
            settle::collect_batch(cx, events, None, start);
        }
        let results = self.prepare_results(cx, gains);
        self.apply_results(cx, results, events, damage_count, start);
    }

    /// The damage events made final (CR 120.4b), each with its recipient's excess across the whole event (CR 120.10) and, on all
    /// but the first, that it was dealt together with the one before it, and the
    /// gains of the prevention effects that gain the damage they prevented - a result of the event even where they prevented
    /// all of it (CR 120.4's Awe Strike example). None where the event has neither: nothing more to do. What was prevented is
    /// announced here, all of the event's at once (CR 615.13), before what is dealt.
    fn dealt_events(&mut self, cx: &mut Cx, events: &mut [Event]) -> Option<Vec<(PlayerId, i64)>> {
        replace::damage_prevented(cx);
        let prevention_gains = replace::prevention_gains(cx);
        if events.is_empty() && prevention_gains.is_empty() {
            return None;
        }
        let mut first = true;
        for event in events.iter_mut() {
            if let Event::Damage { target, recipient_excess, together, .. } = event {
                *together = !std::mem::take(&mut first);
                if let Target::Object(id) = target {
                    *recipient_excess = self.dealt.iter().find(|r| r.object == *id).map_or(0, DamageRecipient::excess);
                }
            }
        }
        Some(prevention_gains)
    }

    /// Every result of the event prepared (CR 120.4c, 616.1) - its replacements applied and its prohibitions judged against the
    /// game as it now is - and none applied yet.
    fn prepare_results(&mut self, cx: &mut Cx, prevention_gains: Vec<(PlayerId, i64)>) -> DamageResults {
        // Each result: its player, its signed amount, whether it is the loss damage dealt to them causes (CR 120.3a), and whose
        // effect it is: a prevention effect's gain is by its controller; lifelink's is by the controller of the spell or ability whose
        // effect dealt the damage, no one's where combat did (CR 120.2a, 120.2b); the loss damage causes is no effect's.
        let mut life: Vec<(PlayerId, i64, bool, Option<PlayerId>)> =
            std::mem::take(&mut self.life).into_iter().map(|(p, amount)| (p, amount, true, None)).collect();
        let by = cx.effect_controller();
        life.extend(std::mem::take(&mut self.lifelink).into_iter().map(|(_, controller, amount)| (controller, amount, false, by)));
        life.extend(prevention_gains.into_iter().map(|(p, amount)| (p, amount, false, Some(p))));
        let mut changes = Vec::with_capacity(life.len());
        let mut counters = std::mem::take(&mut self.counters);
        while let Some(player) = counters.next_player(cx, |player| life.iter().any(|&(p, ..)| p == player)) {
            if life.iter().any(|&(p, ..)| p == player) {
                // All of a player's life results of the event are replaced together (CR 120.4c, 616.1).
                let mut results = Vec::new();
                life.retain(|&(p, amount, damage, by)| if p == player { results.push((amount, damage, by)); false } else { true });
                prepare_damage_life(cx, player, &results, &mut changes);
            } else {
                counters.prepare_next(cx, player, counters::How::Effect);
            }
        }
        // The loyalty counters all of the event's damage to a planeswalker would remove (CR 120.3c), never more than it has.
        for place in 0..self.dealt.len() {
            let DamageRecipient { object, loyalty, .. } = self.dealt[place];
            if loyalty > 0 && live(cx.s(), object) && cx.s().obj(object).zone.is(ZoneKind::Battlefield) {
                let has = cx.s().obj(object).counters(CounterKind::Loyalty).max(0) as u32;
                self.dealt[place].loyalty = replace::loyalty_loss(cx, object, loyalty.min(has));
            }
        }
        // A concession may have changed a recipient or a prohibition. Judge all of them against the same state, before any of the
        // original life, counter or marked-damage results applies.
        let mut changes = changes.into_iter().map(|(player, delta)| (player, delta, 0)).collect(); // no result of damage is life paid
        retain_life_changes(cx, &mut changes);
        counters.retain_allowed(cx);
        DamageResults { changes, counters }
    }

    /// The prepared results applied - the life, the counters, the marked damage and the loyalty and defense removed (CR
    /// 120.3, 120.4d) - and announced with `events[damage_count..]` (CR 603.2c), the damage's triggers looked for over the
    /// history from `start`, the boundary before the instruction.
    fn apply_results(&mut self, cx: &mut Cx, results: DamageResults, events: &mut Vec<Event>, damage_count: usize, start: usize) {
        let DamageResults { changes, counters } = results;
        apply_life_changes(cx, changes, events);
        events.extend(counters.place(cx));
        for recipient in &self.dealt {
            let id = recipient.object;
            if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
                continue;
            }
            if recipient.marked > 0 || recipient.heal_marked || recipient.touched {
                cx.st().update_obj(id, |o| {
                    if recipient.heal_marked {
                        o.damage = 0;
                    }
                    o.damage += recipient.marked;
                    o.deathtouched |= recipient.touched;
                });
            }
            for (kind, amount) in [(CounterKind::Loyalty, recipient.loyalty), (CounterKind::Defense, recipient.defense)] {
                if amount > 0 {
                    let removed = amount.min(cx.s().obj(id).counters(kind).max(0) as u32) as i32;
                    counters::remove(cx, id, kind, removed);
                }
            }
        }
        cx.record_batch(&events[damage_count..]);
        if events.len() > damage_count {
            settle::collect_batch(cx, &events[damage_count..], None, start);
        } else if damage_count > 0 {
            // Damage whose only results are marks or removed counters still leaves a new state to judge (CR 603.8).
            settle::state_triggers_now(cx);
        }
    }
}

/// The last-known row of `source` as it deals damage (`Event::Damage::known`): its characteristics then, `chars`, which the
/// damage was judged by, and its controller.
fn dealer_known(cx: &mut Cx, source: ObjectId, chars: &Chars) -> u32 {
    let row = last_known_from(cx, source, chars);
    cx.st().last_known_push(row)
}

/// The characteristics of a damage component at the damage-dealt stage, before
/// any simultaneous component is processed into life loss, counters or marks.
struct DamageView { source: Chars, target: Option<Chars>, controller: PlayerId, known: u32 }
fn damage_view(cx: &mut Cx, event: &DamageEvent) -> Option<DamageView> {
    if event.amount <= 0 { return None; }
    let target = match event.target {
        Target::Player(p) if cx.s().in_game(p) => None,
        Target::Object(id) if live(cx.s(), id) && cx.s().obj(id).zone.is(ZoneKind::Battlefield) => Some(layers::chars(cx.cards(), cx.s(), &cx.g.log, id)),
        _ => return None,
    };
    let source = layers::source_chars(cx.cards(), cx.s(), &cx.g.log, event.source);
    let controller = cx.controller(event.source);
    let known = dealer_known(cx, event.source, &source);
    Some(DamageView { source, target, controller, known })
}

/// A focused test may exercise one prepared assignment directly; production
/// damage always forms the whole event through `damage_batch`.
#[cfg(test)]
pub fn deal_damage_with(cx: &mut Cx, source: ObjectId, target: Target, amount: u32, combat: bool, batch: &mut DamageBatch) -> Option<Event> {
    let shielded = batch.shielded.iter().copied().find(|&id| target == Target::Object(id));
    let mut event = replace::damage(cx, DamageEvent { source, target, amount, combat, heal_marked: false, shielded });
    if let Some(id) = event.shielded && !batch.shielded.contains(&id) { batch.shielded.push(id); }
    if event.amount > 0 && let Some(by) = protection_prevents(cx, event.source, event.target, event.combat) {
        cx.emit(Event::DamagePrevented { source: event.source, target: event.target, amount: event.amount, combat: event.combat, by, effect: 0 });
        event.amount = 0;
    }
    let view = damage_view(cx, &event);
    apply_damage_with(cx, event, view, batch)
}

fn apply_damage_with(cx: &mut Cx, event: DamageEvent, view: Option<DamageView>, batch: &mut DamageBatch) -> Option<Event> {
    let Some(view) = view else { return None };
    let (source, target, amount, combat, heal_marked) = (event.source, event.target, event.amount, event.combat, event.heal_marked);
    let DamageView { source: source_chars, target: target_chars, controller: source_controller, known } = view;
    match target {
        Target::None | Target::Ability(_) => None,
        Target::Player(p) => {
            // Damage from a source with infect is dealt to a player as that many poison counters (CR 702.90b, 120.3b), and
            // so is damage dealt "as though its source had infect" (Phyrexian Unlife).
            let infect = source_chars.has(Keyword::Infect) || batch.as_though_infect(cx, p);
            // Combat damage dealt to a player by a creature with toxic also gives them poison counters equal to its total
            // toxic value, whatever the amount dealt (CR 702.164c, 120.3g): prevented, no damage is dealt and none are given.
            let toxic = if combat && source_chars.is(CardType::Creature) { source_chars.toxic } else { 0 };
            if !infect {
                // All of this event's noninfect damage to one player causes one loss (CR 120.3a); keep it distinct
                // from every source-level lifelink gain, including a gain later replaced with a loss.
                match batch.life.iter_mut().find(|(player, _)| *player == p) {
                    Some((_, loss)) => *loss -= i64::from(amount),
                    None => batch.life.push((p, -i64::from(amount))),
                }
            }
            let poison = if infect { amount } else { 0 } + u32::from(toxic);
            if poison > 0 {
                // "That source's controller" (CR 120.3b) and "that creature's controller" (CR 702.164c) gives them, at once
                // as results of the one damage, so "if you would put one or more counters" is theirs.
                let by = source_controller;
                batch.counters.push_player(counters::PlayerPlacement {
                    player: p, counts: counters::PlayerCounts { poison, ..Default::default() }, by,
                });
            }
            lifelink(source, source_controller, &source_chars, amount, batch);
            Some(Event::Damage { source, target, amount, kind: DamageKind::new(combat, source_chars.colors), controller: source_controller, recipient_excess: 0, known, together: false })
        }
        Target::Object(id) => {
            if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
                return None;
            }
            let target_chars = target_chars.expect("a permanent damage recipient");
            let deathtouch = source_chars.has(Keyword::Deathtouch);
            // The recipient's characteristics and counters are read before this event deals it damage. Later hits in
            // the same event must not see loyalty already removed or toughness reduced by that event's infect damage.
            let at = match batch.dealt.iter().position(|r| r.object == id) {
                Some(at) => at,
                None => batch.snapshot(cx, id, &target_chars),
            };
            if heal_marked {
                batch.dealt[at].prior_marked = 0;
            }
            batch.dealt[at].amount += amount;
            // CR 120.4a: any damage beyond 1 dealt to a creature by a source with deathtouch is excess, combat or not.
            batch.dealt[at].deathtouch |= deathtouch;
            if target_chars.is(CardType::Creature) {
                if source_chars.has(Keyword::Infect) || source_chars.has(Keyword::Wither) || batch.as_though_wither(cx) {
                    // Damage from a source with infect or wither is dealt to a creature as that many -1/-1 counters (CR
                    // 702.90c, 702.80a, 120.3d), which "that source's controller" puts on it, whoever's turn or spell it is; it is still
                    // damage dealt, so deathtouch counts (CR 702.2b). Put as an effect's: infect and wither are static abilities (CR
                    // 702.90a, 702.80a), static abilities create effects (CR 609.1), and it is their effect, not the turn-based action dealing
                    // combat damage, that puts the counters (CR 120.3d) - so "if an effect would put counters" applies.
                    let mut counts = [0; CounterKind::COUNT];
                    counts[CounterKind::MinusOne as usize] = amount.min(i32::MAX as u32) as i32;
                    batch.counters.push(counters::Placement { object: id, counts, by: source_controller });
                } else {
                    // CR 614.1a: healing removes the marks from before this event, never this event's own marks.
                    batch.dealt[at].heal_marked |= heal_marked;
                    batch.dealt[at].marked += amount;
                }
                batch.dealt[at].touched |= deathtouch;
            }
            // Loyalty and defense removal are also results, not updates made while damage replacements or another
            // player's result choices are still pending (CR 120.3c, 120.3h, 120.4c-d).
            if target_chars.is(CardType::Battle) {
                batch.dealt[at].defense += amount;
            }
            if target_chars.is(CardType::Planeswalker) {
                batch.dealt[at].loyalty += amount;
            }
            lifelink(source, source_controller, &source_chars, amount, batch);
            // What the recipient was as it was dealt the damage (CR 120.3d-e): "deals damage to a creature" asks it later.
            let kind = DamageKind::new(combat, source_chars.colors).to_creature(target_chars.is(CardType::Creature));
            Some(Event::Damage { source, target, amount, kind, controller: source_controller, recipient_excess: 0, known, together: false })
        }
    }
}

/// Whether protection prevents the damage `source` is about to deal to `target` (CR 702.16e): a permanent's protection from
/// the source's qualities or its controller, or a player's protection from either or from everything (CR 702.16j, 702.16k),
/// unless the damage can't be prevented (CR 615.12). The object whose protection it is - the
/// permanent, or the source of the player's effect or static ability - for a player ordering it with replacement effects
/// (CR 616.1).
pub(crate) fn protection_prevents(cx: &Cx, source: ObjectId, target: Target, combat: bool) -> Option<ObjectId> {
    // Protection prevents damage from a source with the quality (CR 702.16e): the source as a source of damage,
    // colorless where a static ability makes it a colorless source of damage (Ghostly Flame), while targeting,
    // blocking and attaching ask the object's own colors (CR 702.16b-d, f).
    let read = || {
        let chars = cx.damage_source_chars(source);
        (chars, cantrip_api::mana_value_of(&|card| cx.card(card), cx.s(), source, &chars))
    };
    let by = match target {
        Target::Player(p) => layers::player_protection(cx.cards(), cx.s(), &cx.g.log, p, cx.controller(source), read)?,
        Target::Object(id) => {
            if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
                return None;
            }
            let target_chars = layers::chars(cx.cards(), cx.s(), &cx.g.log, id);
            if !target_chars.has_protection() {
                return None;
            }
            let (source_chars, mana_value) = read();
            if !target_chars.protected_from_by(&source_chars, || mana_value, cx.controller(source))
                && !layers::cast_this_turn_barred(&target_chars, cx.s(), || cx.history(), source)
            {
                return None;
            }
            id
        }
        _ => return None,
    };
    damage_can_be_prevented(cx, source, target, combat).then_some(by)
}

/// Every protection that would prevent the damage `protection_prevents` is asked of, the one it answers with first: each quality
/// of the source the recipient has protection from is an ability, and a prevention effect, of its own (CR 702.16h, 702.16m).
pub(crate) fn protections_prevent(cx: &Cx, source: ObjectId, target: Target, combat: bool) -> Vec<(ObjectId, ProtectionQuality)> {
    if protection_prevents(cx, source, target, combat).is_none() {
        return Vec::new();
    }
    let chars = cx.damage_source_chars(source);
    let mana_value = cantrip_api::mana_value_of(&|card| cx.card(card), cx.s(), source, &chars);
    match target {
        Target::Player(p) => layers::player_protections(cx.cards(), cx.s(), &cx.g.log, p, cx.controller(source), &chars, mana_value),
        Target::Object(id) => {
            let protected = layers::chars(cx.cards(), cx.s(), &cx.g.log, id);
            let mut qualities = protected.protections_from(&chars, mana_value, cx.controller(source));
            if layers::cast_this_turn_barred(&protected, cx.s(), || cx.history(), source) {
                qualities.push(ProtectionQuality::CastThisTurn);
            }
            qualities.into_iter().map(|quality| (id, quality)).collect()
        }
        _ => Vec::new(),
    }
}

/// Whether a prevention effect may prevent the damage `source` is about to deal to `target` (CR 615.12): not in a turn an
/// effect said damage can't be prevented this turn (Bonecrusher Giant's Stomp), nor while a static ability says this damage
/// can't be (Sunspine Lynx's "Damage can't be prevented", Questing Beast's combat damage, Lava Burst's damage to a
/// creature), nor while a resolved rule says so of the recipient (Whippoorwill's "damage that would be dealt to that creature
/// this turn can't be prevented"). Every prevention effect asks it: protection's (CR 702.16e) and those of `replace` (CR 615).
pub(crate) fn damage_can_be_prevented(cx: &Cx, source: ObjectId, target: Target, combat: bool) -> bool {
    let turn = cx.s().turn;
    turn.no_prevention_turn != turn.number && !crate::static_rules::damage_cant_be_prevented(cx, source, target, combat)
}

/// Damage dealt by a source with lifelink also causes its controller to gain that much life (CR 702.15b), as part of
/// the damage event, not a trigger: added to what the source has dealt in this event, gained once it is all dealt.
fn lifelink(source: ObjectId, controller: PlayerId, chars: &Chars, amount: u32, batch: &mut DamageBatch) {
    if chars.has(Keyword::Lifelink) {
        match batch.lifelink.iter_mut().find(|(s, _, _)| *s == source) {
            Some(entry) => entry.2 += i64::from(amount),
            None => batch.lifelink.push((source, controller, amount as i64)),
        }
    }
}

/// Each opponent of `player` still in the game loses `amount` life simultaneously (CR 101.4, 119.3): the total lost.
pub fn each_opponent_loses_life(cx: &mut Cx, player: PlayerId, amount: i32) -> i32 {
    let losses: Vec<_> = cx.s().opponents(player).map(|p| (p, amount)).collect();
    lose_life_together(cx, &losses)
}

/// The losses of one instruction (CR 101.4, 119.3, 608.2h): coalesced per player, replaced in APNAP order (CR 616.1)
/// before any of its life totals change, then announced as one event (CR 603.2c). Only the final losses count towards
/// "life lost this way", not gains or what a replacement effect does besides, once the losses have happened.
pub fn lose_life_together(cx: &mut Cx, losses: &[(PlayerId, i32)]) -> i32 {
    let mut merged: Vec<LifePart> = Vec::with_capacity(losses.len());
    for &(player, n) in losses.iter().filter(|&&(_, n)| n > 0) {
        match merged.iter_mut().find(|loss| loss.player == player) {
            Some(loss) => loss.amount -= i64::from(n),
            None => merged.push(LifePart { player, amount: -i64::from(n), paid: false, by: None }),
        }
    }
    replace::event(cx, |cx| life_together(cx, &merged))
}

/// A change of life that is a part of an event, before anything replaces it (CR 119.3): signed, whether it is life paid (CR
/// 119.4), and the effect doing it, where the event is what effects do besides another (`Doing`).
#[derive(Clone, Copy)]
struct LifePart<'a> {
    player: PlayerId,
    amount: i64,
    paid: bool,
    by: Option<&'a Doing>,
}

/// The changes of life of one simultaneous event, each its own occurrence (CR 101.4, 119.3): replaced and judged allowed
/// (`prepare_life_changes`, `retain_life_changes`) before any of them applies, then announced together (CR 603.2c), as a part
/// of an event its caller carries out (`replace::event`). The life lost.
fn life_together(cx: &mut Cx, life: &[LifePart]) -> i32 {
    let mut changes = prepare_life_changes(cx, life);
    retain_life_changes(cx, &mut changes);
    let mut events = Vec::with_capacity(changes.len());
    let total = apply_life_changes(cx, changes, &mut events);
    if !events.is_empty() {
        cx.emit_batch(&events, None);
    }
    total
}

/// Life costs chosen for one resolving instruction, each for a permanent, and the destruction of every permanent of
/// `permanents` no payment is made for, all at once (CR 101.4, 118.12a, 608.2e): Cleansing's "for each land, destroy that
/// land unless any player pays 1 life". A payment is made only by a payer still in the game (CR 800.4a) who can pay it
/// together with their earlier payments here (CR 118.3, 119.4); one that can't be made leaves its permanent unpaid for.
pub fn pay_life_with_permanents(cx: &mut Cx, source: ObjectId, permanents: &[ObjectId], payments: &[(PlayerId, u32, ObjectId)]) {
    pay_life_while_the_unpaid_move(cx, source, payments, |cx, paid| {
        permanents.iter().copied()
            .filter(|&id| !paid(id) && cx.can_destroy(id))
            .map(|id| Moving { reason: Some(ZoneReason::Destroy), ..Moving::to(id, Zone::graveyard(cx.s().obj(id).owner)) })
            .collect()
    });
}

/// `pay_life_with_permanents` where each permanent no payment is made for is sacrificed (CR 701.21a) by the player named with it,
/// judged as `sacrifice_each` judges it: Killing Wave's "for each creature, its controller sacrifices it unless they pay X life".
pub fn pay_life_or_sacrifice(cx: &mut Cx, source: ObjectId, permanents: &[(PlayerId, ObjectId)], payments: &[(PlayerId, u32, ObjectId)]) {
    pay_life_while_the_unpaid_move(cx, source, payments, |cx, paid| {
        let unpaid: Vec<(PlayerId, ObjectId)> = permanents.iter().copied().filter(|&(_, id)| !paid(id)).collect();
        sacrifice_moves(cx, &unpaid)
    });
}

/// The life costs of `pay_life_with_permanents` and, at once with them, the moves `unpaid` makes of the permanents no payment
/// is made for (it is told which have one).
fn pay_life_while_the_unpaid_move(cx: &mut Cx, source: ObjectId, payments: &[(PlayerId, u32, ObjectId)], unpaid: impl FnOnce(&Cx, &dyn Fn(ObjectId) -> bool) -> Vec<Moving>) {
    replace::event(cx, |cx| cx.one_event(|cx| pay_life_while_the_unpaid_move_at_once(cx, source, payments, unpaid)));
}

fn pay_life_while_the_unpaid_move_at_once(cx: &mut Cx, source: ObjectId, payments: &[(PlayerId, u32, ObjectId)], unpaid: impl FnOnce(&Cx, &dyn Fn(ObjectId) -> bool) -> Vec<Moving>) {
    let mut left: Vec<(PlayerId, u32)> = Vec::new();
    let mut made = Vec::with_capacity(payments.len());
    for &(payer, amount, permanent) in payments {
        if !cx.s().in_game(payer) { continue; }
        let i = match left.iter().position(|&(p, _)| p == payer) {
            Some(i) => i,
            None => { left.push((payer, crate::pay::bans::payable_life(cx, payer).max(0) as u32)); left.len() - 1 }
        };
        let Some(rest) = left[i].1.checked_sub(amount) else { continue };
        left[i].1 = rest;
        made.push((payer, amount, permanent));
    }
    // Each payment made is a resolution cost, with its own receipt identity even when several are simultaneous.
    let resolving = if cx.g.mana_interval.is_none() {
        cx.s().agenda.get(cx.frame).and_then(|frame| match frame.kind {
            cantrip_state::FrameKind::Resolve { serial } => Some(serial),
            _ => None,
        })
    } else { None };
    for &(payer, _, _) in &made {
        let payment = cx.g.log.len() as u32;
        cx.record(Event::ResolutionPaymentBegan { payment, source, payer, resolving });
    }
    let life: Vec<_> = made.iter().filter(|&&(_, n, _)| n != 0).map(|&(player, n, _)| LifePart { player, amount: -i64::from(n), paid: true, by: None }).collect();
    let moves = unpaid(cx, &|id| made.iter().any(|&(_, _, paid)| paid == id));
    if moves.is_empty() {
        life_together(cx, &life);
    } else {
        cx.instruction(|cx| move_together_in_event(cx, &moves, ZoneReason::Other, Alongside { changes: life, ..Alongside::default() }), |_| true);
    }
}

/// What happens as one event (CR 101.4, 614.6, 615.5), each part with the effect it is of where it is what that does besides
/// changing another event (`replace::carry_out`), and none where it is of the instruction under way (`Game::together`): the one
/// place that works such parts out and makes them happen. Every replacement and prohibition of every part is judged against
/// the game as it is before any of them happens, then they all happen and are announced together (CR 603.2c) - the discards'
/// own events after them, as every discard's are (`discard_events`). What an effect does meets only the replacement effects
/// that have not had their opportunity at the event it applied to (CR 614.5, `Doing`). The life lost by the changes of life
/// (the damage's is its own result, CR 120.3a).
pub(crate) fn together(cx: &mut Cx, parts: &[(Option<&Doing>, Together)]) -> i32 {
    let lost = replace::event(cx, |cx| cx.one_event(|cx| together_at_once(cx, parts)).unwrap_or_else(|_| {
        // A question with no answer yet leaves the run to be redone with it.
        replace::event_stopped(cx);
        0
    }));
    let losing: Vec<PlayerId> = parts.iter().filter_map(|(_, part)| if let Together::LoseGame { player } = *part { Some(player) } else { None }).collect();
    if !losing.is_empty() {
        lose_game_together(cx, &losing);
    }
    lost
}

fn together_at_once(cx: &mut Cx, parts: &[(Option<&Doing>, Together)]) -> R<i32> {
    let mut sorted = Sorted::default();
    sorted.add(cx, parts);
    if sorted.discards.is_empty() && sorted.leaving.is_empty() && sorted.hits.is_empty() && !sorted.more {
        return Ok(life_together(cx, &sorted.changes));
    }
    cx.instruction(|cx| {
        let start = cx.g.log.len();
        let hits = std::mem::take(&mut sorted.hits);
        let mut formed = if hits.is_empty() { None } else {
            let (_, events, batch) = cx.working_out(|cx| as_one(cx, parts, |part| matches!(part, Together::Damage { .. }), |cx| damage_formed(cx, &hits, false)));
            Some((events, batch))
        };
        happen_at_once(cx, parts, sorted, formed.as_mut().map(|(events, batch)| (events, batch)), start)
    }, |done| done.is_ok())
}

/// The parts of one event sorted by what is done with them, each judged as the game is (`Together`).
#[derive(Default)]
struct Sorted<'a> {
    changes: Vec<LifePart<'a>>,
    discards: Vec<Moving>,
    /// The permanents sacrificed and destroyed, and the cards exiled by name.
    leaving: Vec<Moving>,
    hits: Vec<(ObjectId, Target, u32)>,
    /// There are parts of the other kinds, which `alongside` works out.
    more: bool,
}

impl<'a> Sorted<'a> {
    fn add(&mut self, cx: &mut Cx, parts: &[(Option<&'a Doing>, Together)]) {
        for &(by, part) in parts {
            match part {
                Together::Life { player, amount } if amount != 0 => self.changes.push(LifePart { player, amount: i64::from(amount), paid: false, by }),
                Together::Discard { card } => self.discards.extend(doing(cx, by, |cx| discard_moves(cx, &[card], &[], false))),
                Together::Sacrifice { player, permanent } => self.leaving.extend(doing(cx, by, |cx| sacrifice_moves(cx, &[(player, permanent)]))),
                Together::Destroy { permanent, by_rules } if cx.can_destroy(permanent) => {
                    let to = Zone::graveyard(cx.s().obj(permanent).owner);
                    let reason = if by_rules { ZoneReason::StateBased } else { ZoneReason::Destroy };
                    self.leaving.push(Moving { reason: Some(reason), destroy: true, ..Moving::to(permanent, to) });
                }
                Together::DestroyNoRegen { permanent } if cx.can_destroy(permanent) => {
                    let to = Zone::graveyard(cx.s().obj(permanent).owner);
                    self.leaving.push(Moving { reason: Some(ZoneReason::DestroyNoRegen), ..Moving::to(permanent, to) });
                }
                Together::Exile { card } => {
                    let exiled = live_ones(cx, &[card]).into_iter().map(|id| Moving { reason: Some(ZoneReason::Exile), ..Moving::to(id, Zone::exile(cx.s().obj(id).owner)) });
                    self.leaving.extend(exiled);
                }
                // The loss waits for the event (`together`).
                Together::LoseGame { .. } => {}
                // Zero damage is no event (CR 120.8).
                Together::Damage { source, to, amount } if amount != 0 => self.hits.push((source, to, amount)),
                Together::Life { .. } | Together::Damage { .. } | Together::Destroy { .. } | Together::DestroyNoRegen { .. } => {}
                _ => self.more = true,
            }
        }
    }
}

/// The parts of one event, `given` as they are sorted, and the damage of it, formed (`damage_formed`) and not yet dealt, all happen at one time,
/// with what the replacement effects on that damage do instead of it (CR 614.6, `replace::with_the_event`). `start` is the
/// length of the history before the event. The life lost, but for the damage's; the events of the damage and of its results
/// are left in its events.
fn happen_at_once(
    cx: &mut Cx,
    parts: &[(Option<&Doing>, Together)],
    given: Sorted,
    mut formed: Option<(&mut Vec<Event>, &mut DamageBatch)>,
    start: usize,
) -> R<i32> {
    // What the instruction has named to be sacrificed or exiled is on its way, so none of these effects can choose it as well.
    let instead = if formed.is_some() && replace::more_with_the_event(cx) {
        let listed = cx.s().moving_together.borrow().len();
        cx.s().moving_together.borrow_mut().extend(given.leaving.iter().filter(|m| matches!(m.reason, Some(ZoneReason::Sacrifice | ZoneReason::Exile))).map(|m| m.id));
        let instead = cx.working_out(replace::with_the_event);
        cx.s().moving_together.borrow_mut().truncate(listed);
        instead
    } else {
        Vec::new()
    };
    let (mut sorted, joined);
    let parts = if instead.is_empty() {
        sorted = given;
        parts
    } else {
        let more: Vec<(Option<&Doing>, Together)> = instead.iter().flat_map(|(by, with)| with.iter().map(move |&part| (Some(by), part))).collect();
        sorted = given;
        cx.own_text(false, |cx| sorted.add(cx, &more));
        joined = [parts, &more].concat();
        &joined[..]
    };
    let discarding = sorted.discards.len();
    let mut moves = sorted.discards;
    moves.append(&mut sorted.leaving);
    // The damage is formed and every result of it prepared first (CR 120.4c), and then the rest worked out, nothing of any of
    // it done yet. Then the moves, the changes of life and all else are made and announced with the damage, one batch: the
    // moves' look-back is taken before any part (CR 603.10a), and a permanent that leaves in the event doesn't see the damage
    // (CR 603.10). Then the damage's results are applied and announced (CR 120.4d), over the history from before the event.
    let (results, mut with) = cx.working_out(|cx| {
        let results = formed.as_mut().and_then(|(dealt, batch)| {
            as_one(cx, parts, |part| matches!(part, Together::Damage { .. }), |cx| batch.dealt_events(cx, dealt).map(|gains| batch.prepare_results(cx, gains)))
        });
        alongside(cx, parts, sorted.changes, &mut moves).map(|with| (results, with))
    })?;
    let dealt: &[Event] = formed.as_ref().map_or(&[], |(events, _)| &events[..]);
    let lost = if moves.is_empty() {
        cx.event_happens();
        with.retain(cx);
        let before: Vec<ObjectId> = cx.s().battlefield().to_vec();
        let mut events = dealt.to_vec();
        let lost = with.happen(cx, &mut events);
        if !events.is_empty() {
            cx.record_batch(&events);
            crate::library_visibility::sync(cx);
            // Nothing leaves, so nothing looks back (CR 603.10a).
            let then = settle::Then::none();
            settle::collect_batch(cx, &events, Some(settle::Before { battlefield: &before, then: &then, seen_by_all: &[] }), start);
        }
        lost
    } else {
        with.dealt = dealt;
        let moved = |part: &Together| matches!(part, Together::Sacrifice { .. } | Together::Destroy { .. } | Together::DestroyNoRegen { .. } | Together::Discard { .. } | Together::Exile { .. } | Together::ExileFromTop { .. } | Together::Mill { .. });
        let (_, seen, lost) = as_one(cx, parts, moved, |cx| move_together_in_event(cx, &moves, ZoneReason::Other, with));
        let events = discarded_events(cx, &moves[..discarding], &seen);
        if !events.is_empty() {
            cx.emit_batch(&events, None);
        }
        lost
    };
    if let (Some(results), Some((dealt, batch))) = (results, formed) {
        let damage_count = dealt.len();
        batch.apply_results(cx, results, dealt, damage_count, start);
    }
    Ok(lost)
}

/// What happens in one event with the objects that move in it, worked out before any of it happens.
#[derive(Default)]
struct Alongside<'a> {
    /// The damage dealt (`DamageBatch::dealt_events`): its results are the caller's to apply after the event (CR 120.4c-d).
    dealt: &'a [Event],
    /// The changes of life whose replacements are still to be worked out, with the moves' (`replace::mixed_life_and_zone`).
    changes: Vec<LifePart<'a>>,
    /// Those worked out, each with the life paid by it (`Event::LifeChange::paid`).
    life: Vec<(PlayerId, i32, u32)>,
    tokens: Vec<TokenEntry>,
    counters: Vec<counters::Batch>,
    /// The counters removed, each with who removes them.
    removed: Vec<(Option<PlayerId>, ObjectId, CounterKind, i32)>,
    /// The moves whose replacements the caller has worked out (`judge_moves`).
    judged: Vec<Judged>,
    /// The attachments that become unattached where they are (CR 701.3d), told of with those the moves end (`coming_off`).
    unattached: Vec<ObjectId>,
    /// The players who lose in the state-based check that makes the moves: what they own leaves in the same event (CR 704.3, 800.4a).
    losing: &'a [PlayerId],
}

impl Alongside<'_> {
    /// Judged once more when every question of the event is answered, before any of it happens (CR 101.2, 101.4): a player
    /// who conceded at one has left (CR 800.4a-b).
    fn retain(&mut self, cx: &Cx) {
        self.tokens.retain(|token| token.can_still_enter(cx));
        for counters in &mut self.counters {
            counters.retain_allowed(cx);
        }
        retain_life_changes(cx, &mut self.life);
    }

    /// It happens, but for the damage, already dealt: what is to be announced of it is added to `events`. The life lost.
    fn happen(self, cx: &mut Cx, events: &mut Vec<Event>) -> i32 {
        for &attachment in &self.unattached {
            if live(cx.s(), attachment) {
                cx.st().update_obj(attachment, |o| (o.attached_to, o.attached_player, o.bestowed) = (None, None, false));
            }
        }
        if !self.tokens.is_empty() {
            tokens_enter(cx, &self.tokens, None, None, events);
        }
        for mut counters in self.counters {
            counters.retain_there(cx);
            events.extend(counters.place(cx));
        }
        let lost = apply_life_changes(cx, self.life, events);
        for (by, object, kind, n) in self.removed {
            events.extend(counters::take_off(cx, object, kind, n, by));
        }
        lost
    }
}

/// What happens with `moves`, the objects of `parts` that were named, and the damage: each player's parts worked out in APNAP
/// order (CR 101.4, 616.1) - what would change the tokens they create, the counters put on what is theirs, the changes of their
/// life (`changes`) and the cards they mill. The cards moved from the top of a library are added to `moves`.
fn alongside<'a>(cx: &mut Cx, parts: &[(Option<&Doing>, Together)], changes: Vec<LifePart<'a>>, moves: &mut Vec<Moving>) -> R<Alongside<'a>> {
    // With objects named to move, whose replacements are ordered among those of the changes of life, those wait for the moves.
    let (changes, with_moves) = if moves.is_empty() { (changes, Vec::new()) } else { (Vec::new(), changes) };
    let mut with = Alongside { changes: with_moves, ..Alongside::default() };
    // What one player puts on an object is one placement, whatever several sources and effects it is of (`counters::Batch::push`).
    // Each is prepared as the player whose object it is on comes.
    let mut counters: Vec<(ObjectId, counters::Batch)> = Vec::new();
    for &(by, part) in parts {
        if let Together::PutCounters { on, kind, count: count @ 1.. } = part {
            let putter = doing(cx, by, |cx| cx.doer());
            let mut counts = [0; CounterKind::COUNT];
            counts[kind as usize] = count as i32;
            let at = counters.iter().position(|(object, _)| *object == on).unwrap_or_else(|| {
                counters.push((on, counters::Batch::default()));
                counters.len() - 1
            });
            counters[at].1.push(counters::Placement { object: on, counts, by: putter });
        }
    }
    let apnap: Vec<PlayerId> = cx.s().apnap().collect();
    for player in apnap {
        let creates = |part: &Together| matches!(*part, Together::CreateTokens { player: p, count: 1.., .. } if p == player);
        let mut tokens: Vec<(CardId, Option<Copiable>, PlayerId)> = Vec::new();
        for &(by, part) in parts {
            if let Together::CreateTokens { token, count, .. } = part
                && creates(&part)
            {
                let card = cx.cards().id_of(token);
                let words = by.map_or_else(|| creating_words(cx, None), |by| by.words);
                tokens.extend(std::iter::repeat_n((card, token_copy(cx.cards(), card, None, words), player), tokens_asked(count)));
            }
        }
        if !tokens.is_empty() {
            let entering = as_one(cx, parts, creates, |cx| {
                let tokens = replace::token_batch(cx, &tokens).map_or_else(|| tokens.iter().map(NewToken::asked).collect(), |(tokens, _)| tokens);
                token_entries(cx, &tokens, false, &[], None, &[], &|_| None)
            })?;
            with.tokens.extend(entering);
        }
        for (object, batch) in &mut counters {
            let puts = |part: &Together| matches!(*part, Together::PutCounters { on, .. } if on == *object);
            while batch.next_player(cx, |_| false) == Some(player) {
                as_one(cx, parts, puts, |cx| batch.prepare_next(cx, player, counters::How::Effect));
            }
        }
        prepare_life_changes_of(cx, player, &changes, &mut with.life);
        let (mut exiled, mut milled) = (0, 0);
        for (_, part) in parts {
            match *part {
                Together::ExileFromTop { player: p, count } if p == player => exiled += count,
                Together::Mill { player: p, count } if p == player => milled += count,
                _ => {}
            }
        }
        if milled > 0 {
            let mills = |part: &Together| matches!(*part, Together::Mill { player: p, .. } if p == player);
            milled = as_one(cx, parts, mills, |cx| replace::mill_count(cx, player, milled));
        }
        // The top cards, a token there being none (CR 108.2b): the ones exiled, then the ones milled from under them.
        let mut top = cx.s().library_cards(player);
        moves.extend(top.by_ref().take(exiled as usize).map(|id| Moving { reason: Some(ZoneReason::Exile), ..Moving::to(id, Zone::exile(player)) }));
        moves.extend(top.take(milled as usize).map(|id| Moving { reason: Some(ZoneReason::Mill), ..Moving::to(id, Zone::graveyard(player)) }));
    }
    with.counters = counters.into_iter().map(|(_, batch)| batch).collect();
    // The tokens receive their timestamps at once, whoever creates them (CR 613.7m).
    let receiving: Vec<Receiving> = with.tokens.iter().map(|token| Receiving::entering(cx, &token.entering)).collect();
    for (rank, place) in timestamp_order::chosen(cx, &receiving)?.into_iter().enumerate() {
        with.tokens[place].rank = rank;
    }
    for &(by, part) in parts {
        if let Together::RemoveCounters { from, kind, count } = part {
            with.removed.push((doing(cx, by, |cx| cx.acting_player()), from, kind, count as i32));
        }
    }
    Ok(with)
}

/// `f` as the doing of the effect `by` (`Doing::run`), or of the instruction under way where there is none.
fn doing<T>(cx: &mut Cx, by: Option<&Doing>, f: impl FnOnce(&mut Cx) -> T) -> T {
    match by {
        Some(by) => by.run(cx, f),
        None => f(cx),
    }
}

/// `f` as the doing of those whose parts `theirs` picks, all of them done as one thing - the tokens a player creates, the cards
/// they mill. What several effects do so meets only the replacement effects that had their opportunity at no event of theirs
/// (CR 614.5).
fn as_one<T>(cx: &mut Cx, parts: &[(Option<&Doing>, Together)], theirs: impl Fn(&Together) -> bool, f: impl FnOnce(&mut Cx) -> T) -> T {
    let mut of: Vec<&Doing> = Vec::new();
    for by in parts.iter().filter(|(_, part)| theirs(part)).filter_map(|&(by, _)| by) {
        if !of.iter().any(|same| std::ptr::eq(*same, by)) {
            of.push(by);
        }
    }
    if let [] | [_] = of[..] {
        return doing(cx, of.first().copied(), f);
    }
    let applied = of.iter().flat_map(|by| by.applied.iter().copied()).collect();
    let outer = std::mem::replace(&mut cx.lineage, applied);
    let result = f(cx);
    cx.lineage = outer;
    result
}

/// Life results of one simultaneous event (CR 101.4, 120.4c, 616.1), with signed amounts, each its own occurrence: a player
/// who loses life "the appropriate number of times" (Rottenmouth Viper's rulings) suffers that many losses, each replaced on
/// its own and announced as its own change, so "whenever a player loses life" triggers for each (CR 603.2c). A caller whose
/// results are one loss for each player merges them first (`lose_life_together`); damage's are one loss for each player and
/// one lifelink gain for each source (CR 119.9-10, 702.15e). Replacements run in APNAP order, each player's results in the
/// order given, before any original life update, including when a replacement changes a result's sign. Each is given back with
/// how much life was paid by it (CR 119.4), whatever the effects made of it.
fn prepare_life_changes(cx: &mut Cx, changes: &[LifePart]) -> Vec<(PlayerId, i32, u32)> {
    let mut prepared = Vec::with_capacity(changes.len());
    if changes.is_empty() {
        return prepared;
    }
    cx.at_once(|cx| {
        for player in cx.s().apnap() {
            prepare_life_changes_of(cx, player, changes, &mut prepared);
        }
    });
    prepared
}

/// `prepare_life_changes` for the changes of `player`'s life among `changes`.
fn prepare_life_changes_of(cx: &mut Cx, player: PlayerId, changes: &[LifePart], prepared: &mut Vec<(PlayerId, i32, u32)>) {
    for &LifePart { amount, paid, by, .. } in changes.iter().filter(|c| c.player == player) {
        let delta = doing(cx, by, |cx| prepare_life_change(cx, player, amount, paid));
        if delta != 0 {
            prepared.push((player, delta, if paid { amount.unsigned_abs() as u32 } else { 0 }));
        }
    }
}

/// One player's life results of one damage event (CR 120.4c), signed, each with whether it is the loss the damage dealt to
/// them causes (CR 120.3a) and whose effect it is (`LifeChange::by`): judged as `prepare_life_change` judges one change - a
/// gain the player can't have, a loss they can't have or a life total that can't change is no result, before the effects and
/// of what they leave (CR 119.7-8) - but replaced together, as results of one event (`replace::damage_life_results`,
/// CR 616.1). What is left of each, in order, is added to `changes`.
fn prepare_damage_life(cx: &mut Cx, player: PlayerId, results: &[(i64, bool, Option<PlayerId>)], changes: &mut Vec<(PlayerId, i32)>) {
    let allowed = |cx: &Cx, amount: i32| amount != 0 && cx.s().in_game(player) && !blocked(cx, player, amount) && !life_total_cant_change(cx.s(), player);
    if !replace::possible(cx, None) {
        changes.extend(results.iter().map(|&(amount, ..)| amount as i32).filter(|&amount| allowed(cx, amount)).map(|amount| (player, amount)));
        return;
    }
    let mut proposals: Vec<Proposal> = results.iter().filter_map(|&(amount, damage, by)| {
        let amount = amount as i32;
        allowed(cx, amount).then_some(Proposal::LifeChange(LifeChange { player, amount, damage, alongside: 0, paid: 0, by }))
    }).collect();
    replace::damage_life_results(cx, &mut proposals);
    changes.extend(proposals.into_iter().filter_map(|p| match p {
        Proposal::LifeChange(l) if l.amount != 0 && cx.s().in_game(player) && !blocked(cx, player, l.amount) => Some((player, l.amount)),
        _ => None,
    }));
}

/// A concession at a later change's question may remove a player or change a prohibition. Judge every final prohibition
/// before applying any original result, including the counter results of damage (CR 101.2, 120.4c-d).
fn retain_life_changes(cx: &Cx, changes: &mut Vec<(PlayerId, i32, u32)>) {
    changes.retain(|&(player, delta, _)| cx.s().in_game(player) && !life_total_cant_change(cx.s(), player) && !blocked(cx, player, delta));
}

/// Apply prepared, allowed life results through the journal, returning the life actually lost and leaving their
/// announcements with the caller. Damage announces them with its other results, an explicit loss instruction on its own
/// (CR 603.2c). No replacement or prohibition is judged against a partially applied simultaneous event.
fn apply_life_changes(cx: &mut Cx, changes: Vec<(PlayerId, i32, u32)>, events: &mut Vec<Event>) -> i32 {
    let mut total = 0i64;
    for (player, delta, paid) in changes {
        cx.st().update_player(player, |p| p.life += delta);
        if delta < 0 {
            total -= i64::from(delta);
        }
        events.push(Event::LifeChange { player, delta, paid });
    }
    total as i32
}

/// Whether `player`'s life total can't change (CR 119.7, 119.8): a resolved effect says so (`EffectKind::LifeTotalCantChange`).
pub fn life_total_cant_change(s: &GameState, player: PlayerId) -> bool {
    !s.effects.is_empty() && s.effects.iter().any(|e| e.kind == EffectKind::LifeTotalCantChange(player))
}

/// Whether `player` could gain life now (`Query::can_gain_life`, CR 119.7).
pub fn can_gain_life(q: &dyn Query, cards: &'static CardTable, player: PlayerId) -> bool {
    !crate::static_rules::cant_gain_life(q, cards, player) && !life_total_cant_change(q.state(), player)
}

/// `player`'s life total goes up or down by `delta` (CR 119.3): an effect's, a cost's (CR 119.4), or a life total set to a
/// number (CR 119.5). Simultaneous losses and damage results use the same preparation through `prepare_life_changes`,
/// deferring their updates and announcement until every player's change is prepared.
pub fn change_life(cx: &mut Cx, player: PlayerId, delta: impl Into<i64>) {
    change_life_as(cx, player, delta, false);
}

/// `player` pays `amount` life (CR 119.4, 118.3): losing it (CR 119.4), as `change_life` does, but a change the effects that
/// replace "paying life" can see (`LifeChange::paid`), and one an effect that leaves nothing of it pays in full - the cost is paid
/// (Ashiok, Wicked Manipulator). Whether it can be paid is judged before it is made (`pay::bans::can_pay_life`).
pub fn pay_life(cx: &mut Cx, player: PlayerId, amount: i32) {
    change_life_as(cx, player, -i64::from(amount), true);
}

fn change_life_as(cx: &mut Cx, player: PlayerId, delta: impl Into<i64>, paid: bool) {
    let amount: i64 = delta.into();
    replace::event(cx, |cx| {
        let delta = prepare_life_change(cx, player, amount, paid);
        if delta == 0 {
            return;
        }
        cx.st().update_player(player, |p| p.life += delta);
        // CR 702.179d: an opponent losing life during the turn of a player with speed triggers its inherent ability
        // (`designations::inherent_triggers`).
        cx.emit(Event::LifeChange { player, delta, paid: if paid { amount.unsigned_abs() as u32 } else { 0 } });
    });
}

/// The shared life-change pipeline before its update: single-player changes apply it at once; simultaneous losses and
/// damage results prepare every player's changes first (CR 101.4, 120.4c, 614.1a, 616.1).
fn prepare_life_change(cx: &mut Cx, player: PlayerId, delta: impl Into<i64>, paid: bool) -> i32 {
    let delta = delta.into() as i32;
    if delta == 0 || !cx.s().in_game(player) {
        return 0;
    }
    // CR 119.7: a player who can't gain life gains none, and nothing happens: no life gain event, so nothing that
    // triggers on one (CR 119.9) triggers, and no replacement effect of a life gain event does anything.
    if blocked(cx, player, delta) {
        return 0;
    }
    // CR 119.7, 119.8: a player whose life total can't change gains and loses none, and nothing replaces what can't happen
    // (Teferi's Protection's rulings: "Words of Worship's effect ... ends up replacing the event with nothing").
    if life_total_cant_change(cx.s(), player) {
        return 0;
    }
    if delta > 0 && let Some(advice) = cx.g.hypothetical_chance.as_mut() {
        advice.life_gain |= 1 << player.0;
    }
    // CR 614.1a, 616.1: "you gain that much life plus 1 instead", "they lose twice that much life instead". The event
    // history records the life that actually changed. A gain an effect turned into a loss, or a loss into a gain, the player
    // can't have is nothing (the Platinum Emperion rulings).
    let delta = crate::replace::life_change(cx, player, delta, paid);
    if delta == 0 || !cx.s().in_game(player) || blocked(cx, player, delta) {
        return 0;
    }
    delta
}

/// Whether `player` can't have this change of life: a gain while they can't gain life (CR 119.7), a loss while they can't lose
/// life (CR 119.8).
fn blocked(cx: &Cx, player: PlayerId, delta: i32) -> bool {
    if delta > 0 {
        crate::static_rules::cant_gain_life(cx, cx.cards(), player)
    } else {
        crate::static_rules::cant_lose_life(cx, cx.cards(), player)
    }
}

/// Regeneration (CR 701.19a-b): tap, heal and remove from combat. Only those
/// whose replacement came from a shield use one up; a static ability consumes
/// no shield. The replacement was judged before the simultaneous moves.
pub fn regenerate_instead(cx: &mut Cx, ids: &[(ObjectId, bool)]) -> Vec<ObjectId> {
    let mut saved = Vec::new();
    for &(id, shield) in ids {
        if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
            continue;
        }
        if shield {
            let Some(at) = cx.s().effects.iter().position(|e| e.kind == EffectKind::RegenerationShield && e.affected == id) else {
                continue;
            };
            let keep: Vec<bool> = (0..cx.s().effects.len()).map(|i| i != at).collect();
            let effects_before = cx.s().effects.len();
            cx.st().effects_keep(&keep);
            // An effect that ends changes the game with no event (CR 603.8).
            if cx.s().effects.len() < effects_before {
                cx.state_changed();
            }
        }
        cx.st().update_obj(id, |o| {
            o.damage = 0;
            o.deathtouched = false;
        });
        // "Its controller taps it" (CR 701.19a, 701.19b).
        let by = cx.s().obj(id).controller;
        tap(cx, id, by);
        // An attacking or blocking creature that regenerates is removed from combat (CR 506.4) - a planeswalker being attacked
        // that is one too with it; one that is neither is not.
        if cx.s().attackers.iter().any(|a| a.id == id) || cx.s().blockers.contains(&id) {
            remove_from_combat(cx, &[id]);
        }
        cx.emit(Event::Regenerated { permanent: id });
        saved.push(id);
    }
    saved
}


/// Destroys permanents together (CR 701.8a): each that is still the object it was, on the battlefield and not indestructible
/// (CR 702.12b) goes to its owner's graveyard, all at once (CR 603.10a). With `Destroy` a regeneration shield replaces the
/// destruction (CR 701.19a); with `DestroyNoRegen` it does not (CR 701.19c). The new objects.
pub fn destroy_together(cx: &mut Cx, ids: &[ObjectId], reason: ZoneReason) -> Vec<ObjectId> {
    cx.one_event(|cx| {
        let moves: Vec<Moving> = ids
            .iter()
            .copied()
            .filter(|&id| cx.can_destroy(id))
            .map(|id| Moving::to(id, Zone::graveyard(cx.s().obj(id).owner)))
            .collect();
        move_together(cx, &moves, reason)
    })
}

/// Whether `id` enters or leaves a zone in the very move whose entering permanents are being worked out
/// (`GameState::moving_together`): "You can't choose the object that will become that permanent or any other object entering
/// or leaving any zone at the same time that object is entering" (CR 614.13a) for an effect that modifies how it enters.
pub fn moves_already(cx: &Cx, id: ObjectId) -> bool {
    cx.s().moving_together.borrow().contains(&id)
}

/// Whether `player` can sacrifice `id` now, as what is happening would have them (CR 701.21a, 101.2): still the object it
/// was, on the battlefield and controlled by `player` ("a player can't sacrifice ... a permanent they don't control"),
/// nothing says it can't be sacrificed (`static_rules::cant_be_sacrificed`), and, while a spell or ability resolves,
/// nothing forbids that spell or ability to cause `player` to sacrifice (Sigarda, Host of Herons). Nor can it be already on
/// its way in the move whose entering permanents are being worked out (`moves_already`). What `sacrifice` sacrifices, and
/// what a choice of what to sacrifice may take.
pub fn sacrificeable(cx: &Cx, player: PlayerId, id: ObjectId) -> bool {
    live(cx.s(), id)
        && cx.s().obj(id).zone.is(ZoneKind::Battlefield)
        && cx.s().obj(id).controller == player
        && !moves_already(cx, id)
        && !crate::static_rules::cant_be_sacrificed(cx, cx.cards(), id)
        && cx.effect_controller().is_none_or(|by| cantrip_api::may_cause(cx, by, player, cantrip_api::CauseKind::Sacrifice))
        && !own_triggered_ability_cant_take(cx, player, id)
}

/// Whether a triggered ability `player` controls is resolving that can't cause them to sacrifice or exile the permanent `id`
/// (CR 101.2, `static_rules::triggered_ability_cant_cause`: The Master, Multiplied). Only what is done by that player: a
/// permanent an opponent sacrifices for it is not their controller's doing.
pub(crate) fn own_triggered_ability_cant_take(cx: &Cx, player: PlayerId, id: ObjectId) -> bool {
    cx.triggered_ability_controller() == Some(player) && crate::static_rules::triggered_ability_cant_cause(cx, cx.cards(), player, id)
}

/// Whether what is happening may exile `id` (CR 101.2): anything but a permanent the resolving triggered ability can't cause its
/// controller to exile (`own_triggered_ability_cant_take`). An ability exiles by its controller's hand (CR 608.2c, 701.13a).
pub(crate) fn exilable(cx: &Cx, id: ObjectId) -> bool {
    cx.triggered_ability_controller().is_none_or(|by| exilable_by(cx, by, id))
}

/// `exilable`, where `player` is who exiles it.
fn exilable_by(cx: &Cx, player: PlayerId, id: ObjectId) -> bool {
    !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || !own_triggered_ability_cant_take(cx, player, id)
}

/// `live_ones`, for a verb that exiles them: those that may be exiled (`exilable`); the others stay.
fn exilable_ones(cx: &Cx, ids: &[ObjectId]) -> Vec<ObjectId> {
    live_ones(cx, ids).into_iter().filter(|&id| exilable(cx, id)).collect()
}

/// `player` sacrifices permanents (CR 701.21a), together, in the order given: each that is `sacrificeable` by them, so one
/// they don't control, one that can't be sacrificed, or any when the resolving spell or ability can't make them sacrifice,
/// stays (CR 101.2). The new objects.
pub fn sacrifice(cx: &mut Cx, player: PlayerId, ids: &[ObjectId]) -> Vec<ObjectId> {
    let each: Vec<(PlayerId, ObjectId)> = ids.iter().map(|&id| (player, id)).collect();
    sacrifice_each(cx, &each)
}

/// Several players sacrifice permanents at once (CR 701.21a, 101.4): each pair is who sacrifices and what, and each that
/// player can't sacrifice (`sacrificeable`) stays. The new objects, in order.
pub fn sacrifice_each(cx: &mut Cx, each: &[(PlayerId, ObjectId)]) -> Vec<ObjectId> {
    cx.one_event(|cx| {
        let moves = sacrifice_moves(cx, each);
        move_together(cx, &moves, ZoneReason::Sacrifice)
    })
}

/// The moves of `sacrifice_each`: each permanent its player can sacrifice (`sacrificeable`) to its owner's graveyard.
fn sacrifice_moves(cx: &Cx, each: &[(PlayerId, ObjectId)]) -> Vec<Moving> {
    each.iter()
        .filter(|&&(player, id)| sacrificeable(cx, player, id))
        .map(|&(_, id)| Moving { reason: Some(ZoneReason::Sacrifice), ..Moving::to(id, Zone::graveyard(cx.s().obj(id).owner)) })
        .collect()
}

/// The objects among `ids` that are still the objects they were, for a verb that moves them (CR 400.7).
fn live_ones(cx: &Cx, ids: &[ObjectId]) -> Vec<ObjectId> {
    // A phased-out permanent can't be affected by anything (CR 702.26b): an ability that remembered it moves nothing.
    ids.iter().copied().filter(|&id| live(cx.s(), id) && !cx.s().obj(id).zone.is(ZoneKind::PhasedOut)).collect()
}

/// Puts objects together into their owners' graveyards (CR 400.3), in the order given unless their owner arranges them (CR
/// 404.3, `arrange_graveyards`), from anywhere but the battlefield
/// (`Game::put_into_graveyard`): a permanent among them is not moved, as a permanent goes to a graveyard by the verbs that
/// say why (destroy, sacrifice, CR 701.8, 701.21) or a move that names its reason (`Game::move_together`).
pub fn put_into_graveyard(cx: &mut Cx, ids: &[ObjectId]) -> Vec<ObjectId> {
    let ids: Vec<ObjectId> = ids.iter().copied().filter(|&id| !cx.s().obj(id).zone.is(ZoneKind::Battlefield)).collect();
    let moves: Vec<Moving> = live_ones(cx, &ids).into_iter().map(|id| Moving::to(id, Zone::graveyard(cx.s().obj(id).owner))).collect();
    move_together(cx, &moves, ZoneReason::Other)
}

/// Exiles objects together, each to its owner's exile zone (CR 406.2).
pub fn exile_all(cx: &mut Cx, ids: &[ObjectId]) -> Vec<ObjectId> {
    let moves: Vec<Moving> = exilable_ones(cx, ids).into_iter().map(|id| Moving::to(id, Zone::exile(cx.s().obj(id).owner))).collect();
    move_together(cx, &moves, ZoneReason::Exile)
}

/// A number below `bound` from the game's own generator (none is drawn when there is no choice).
pub fn random_below(cx: &mut Cx, bound: u32) -> u32 {
    if bound <= 1 { 0 } else { cx.random_below(bound) }
}

/// Puts cards of a player's library on its top in this order, the first on top, or on its bottom, the last lowest. The
/// cards are already in the library; nothing changes zones.
pub fn arrange_library(cx: &mut Cx, player: PlayerId, top: &[ObjectId], bottom: &[ObjectId]) {
    // A player who has left the game took their library with them (CR 800.4a).
    if !cx.s().in_game(player) {
        return;
    }
    let library = Zone::library(player);
    let scoped: Vec<_> = effect_reveals(cx.g).into_iter()
        .filter(|id| top.contains(id) || bottom.contains(id)).collect();
    let reordered_revealed = cx.s().player(player).revealed_library_top
        .is_some_and(|id| top.contains(&id) || bottom.contains(&id));
    for &id in top.iter().chain(bottom) {
        cx.st().zone_remove(library, id);
    }
    for (at, &id) in top.iter().enumerate() {
        cx.st().zone_insert(library, at, id);
    }
    for &id in bottom {
        cx.st().zone_push(library, id);
    }
    // CR 701.20d: a revealed card in the reordered selection becomes a new object,
    // even when it finishes on top. Renew after ordering so the input IDs stay live.
    if reordered_revealed {
        crate::library_visibility::conceal(cx, player);
    }
    for id in scoped { crate::library_visibility::renew(cx, player, id); }
    crate::library_visibility::sync(cx);
}

/// Puts cards already in a player's library on its bottom in a random order (CR 401.4), the order drawn from the game's own
/// generator.
pub fn bottom_in_random_order(cx: &mut Cx, player: PlayerId, cards: &[ObjectId]) {
    if !cx.s().in_game(player) {
        return;
    }
    let mut cards = cards.to_vec();
    for i in (1..cards.len()).rev() {
        let j = random_below(cx, i as u32 + 1) as usize;
        cards.swap(i, j);
    }
    arrange_library(cx, player, &[], &cards);
    for &card in &cards {
        cx.record(Event::Randomized { player, card });
    }
}

/// Of `new`, the objects a move made, those in a zone of `kind`: what a verb that puts cards into a hand or a library
/// answers with. A replacement that sends one elsewhere (a commander to the command zone, CR 903.9b) means it never was put
/// there (CR 614.6), so "put into your hand this way" leaves it out; "that many", which counts it, does not read this
/// (`cantrip_mechanics::effects::moved_this_way`).
fn arrived_in(cx: &Cx, new: Vec<ObjectId>, kind: ZoneKind) -> Vec<ObjectId> {
    new.into_iter().filter(|&n| cx.s().obj(n).zone.is(kind)).collect()
}

/// Puts objects into their owners' libraries together and arranges them there (CR 401.4). The new objects, in order, of
/// those that arrived in a library (`arrived_in`).
pub fn put_into_library(cx: &mut Cx, ids: &[ObjectId], place: LibraryPlace) -> Vec<ObjectId> {
    as_one_instruction(cx, |cx| put_into_library_ordered(cx, ids, place))
}

/// Pays a cost whose `parts` each put cards on the bottom of their owners' libraries (CR 118.3), chosen already. They are paid one
/// after another in their order, as a cumulative upkeep's are, one for each age counter (CR 702.24a, 601.2h; the Herald of Leshrac
/// ruling: "midway through paying the cost"), so what sees cards leave a graveyard sees each; but whole or not at all, so a player
/// who leaves the game at a question of any part leaves before the first (`Cx::one_event`, CR 800.4a). Whether it was paid.
pub fn pay_bottom_cost(cx: &mut Cx, payer: PlayerId, parts: &[Vec<ObjectId>]) -> bool {
    cx.one_event(|cx| {
        if !cx.s().in_game(payer) || !parts.iter().flatten().all(|&card| live(cx.s(), card)) {
            return false;
        }
        cx.working_out(|cx| {
            for part in parts {
                put_into_library(cx, part, LibraryPlace::Bottom);
            }
        });
        true
    })
}

fn put_into_library_ordered(cx: &mut Cx, ids: &[ObjectId], place: LibraryPlace) -> Vec<ObjectId> {
    // Shuffling specific objects is a separate instruction from moving them. CR 701.24c requires the referenced
    // owners' libraries to be shuffled even when an object has left, or a replacement prevents it from arriving.
    // Shuffling the owner's library doesn't affect a phased-out permanent, so its owner is still a shuffle reference.
    let mut shuffle_owners: Vec<PlayerId> = Vec::new();
    if place == LibraryPlace::ShuffledIn {
        for &id in ids {
            let obj = cx.s().obj(id);
            if !shuffle_owners.contains(&obj.owner) {
                shuffle_owners.push(obj.owner);
            }
        }
    }
    let moves: Vec<Moving> = live_ones(cx, ids).into_iter().map(|id| Moving::to(id, Zone::library(cx.s().obj(id).owner))).collect();
    let new = move_together(cx, &moves, ZoneReason::Other);
    let arrived = arrived_in(cx, new, ZoneKind::Library);
    let owners: Vec<PlayerId> = if place == LibraryPlace::ShuffledIn {
        shuffle_owners
    } else {
        let mut owners = Vec::new();
        for &n in &arrived {
            let owner = cx.s().obj(n).owner;
            if !owners.contains(&owner) {
                owners.push(owner);
            }
        }
        owners
    };
    // A merged permanent's cards are in the order its owner arranged them as they arrived (CR 731.3a): kept together, in
    // that order, wherever in the library they go.
    let groups: Vec<Vec<ObjectId>> = ids
        .iter()
        .filter(|&&id| cx.s().merge_of(id).is_some())
        .map(|&id| Query::became_all(&*cx, id).into_iter().filter(|n| arrived.contains(n)).collect::<Vec<_>>())
        .filter(|g: &Vec<ObjectId>| g.len() > 1)
        .collect();
    for owner in owners {
        let mut mine: Vec<ObjectId> = arrived.iter().copied().filter(|&n| cx.s().obj(n).owner == owner).collect();
        if !groups.is_empty() {
            let library = cx.s().zone(Zone::library(owner));
            let at = |n: &ObjectId| library.iter().position(|c| c == n).unwrap_or(usize::MAX);
            let mut ordered: Vec<ObjectId> = Vec::with_capacity(mine.len());
            for &n in &mine {
                if ordered.contains(&n) {
                    continue;
                }
                match groups.iter().find(|g| g.contains(&n)) {
                    Some(group) => {
                        let mut group = group.clone();
                        group.sort_by_key(at);
                        ordered.extend(group);
                    }
                    None => ordered.push(n),
                }
            }
            mine = ordered;
        }
        match place {
            LibraryPlace::Top => arrange_library(cx, owner, &mine, &[]),
            LibraryPlace::Bottom => arrange_library(cx, owner, &[], &mine),
            LibraryPlace::BottomInRandomOrder => bottom_in_random_order(cx, owner, &mine),
            LibraryPlace::ShuffledIn => crate::turn::shuffle_library(cx, owner),
            LibraryPlace::FromTop(depth) => {
                let library = Zone::library(owner);
                for &id in &mine {
                    cx.st().zone_remove(library, id);
                }
                for (k, &id) in mine.iter().enumerate() {
                    let at = (depth + k).min(cx.s().zone(library).len());
                    cx.st().zone_insert(library, at, id);
                }
            }
        }
    }
    arrived
}

/// Returns objects to their owners' hands together (CR 400.3, 101.4). The new objects, in order, of those that arrived in a
/// hand (`arrived_in`).
pub fn return_to_hand(cx: &mut Cx, ids: &[ObjectId]) -> Vec<ObjectId> {
    return_to_hand_as(cx, ids, false)
}

/// `return_to_hand`, the move `revealed` (`Moving::revealed`) when the instruction moving the cards reveals them.
pub fn return_to_hand_as(cx: &mut Cx, ids: &[ObjectId], revealed: bool) -> Vec<ObjectId> {
    let new = move_toward_hand(cx, ids, revealed);
    arrived_in(cx, new, ZoneKind::Hand)
}

/// The move of `return_to_hand`, answering with every new object it made, wherever a replacement sent it: a cost of
/// returning permanents is paid with all of them (CR 118.11).
pub(crate) fn move_toward_hand(cx: &mut Cx, ids: &[ObjectId], revealed: bool) -> Vec<ObjectId> {
    let moves: Vec<Moving> =
        live_ones(cx, ids).into_iter().map(|id| Moving { revealed, ..Moving::to(id, Zone::hand(cx.s().obj(id).owner)) }).collect();
    move_together(cx, &moves, ZoneReason::Other)
}

/// Brings cards their owners have outside the game into the game, into their owners' hands (CR 400.11b, 108.3b): each
/// arrives as a new object and stays in the game until it ends. Only a card still outside the game moves (CR 400.11c). A
/// basic land of a Limited event's supply (`GameState::outside_supply`) is replaced outside the game by another, since a
/// Limited sideboard holds any number of them.
pub fn bring_into_hand(cx: &mut Cx, ids: &[ObjectId]) -> Vec<ObjectId> {
    bring_into_hand_as(cx, ids, false)
}

/// `bring_into_hand`, the move `revealed` (`Moving::revealed`) when the instruction bringing the cards in reveals them.
pub fn bring_into_hand_as(cx: &mut Cx, ids: &[ObjectId], revealed: bool) -> Vec<ObjectId> {
    bring_into_hand_inner(cx, ids, revealed, false)
}

/// The companion special action (CR 702.139c): unlike ordinary outside-game effects, it is allowed in Commander.
pub fn bring_companion_into_hand(cx: &mut Cx, id: ObjectId) -> Vec<ObjectId> {
    bring_into_hand_inner(cx, &[id], false, true)
}

fn bring_into_hand_inner(cx: &mut Cx, ids: &[ObjectId], revealed: bool, companion: bool) -> Vec<ObjectId> {
    if cx.s().commander && !companion {
        return Vec::new();
    }
    // A basic land of the supply leaves another in its place as it moves (`move_together`).
    let moves: Vec<Moving> = live_ones(cx, ids)
        .into_iter()
        .filter(|&id| cx.s().obj(id).zone.is(ZoneKind::Sideboard))
        .map(|id| Moving { revealed, ..Moving::to(id, Zone::hand(cx.s().obj(id).owner)) })
        .collect();
    let new = move_together(cx, &moves, ZoneReason::Other);
    arrived_in(cx, new, ZoneKind::Hand)
}

/// Ends the effects on `id` whose "for as long as" duration is no longer true of it (CR 611.2b), the moment it stops
/// being true: called wherever a counter is taken off an object, or a permanent untaps, so a condition made true again
/// later never brings such an effect back.
pub fn end_lapsed_durations(cx: &mut Cx, id: ObjectId) {
    if cx.s().settle_held.get() > 0 {
        // A simultaneous instruction settles every conditional duration after all its changes.
        return;
    }
    takeback::settled(cx, Rule::Durations(id), |cx| durations_lapse(cx, id));
}

fn durations_lapse(cx: &mut Cx, id: ObjectId) {
    let obj = cx.s().obj(id).clone();
    if cx.s().effects.iter().any(|e| e.affected == id && !e.duration.holds_for(&obj)) {
        let control = cx.s().effects.iter().any(|e| e.affected == id && !e.duration.holds_for(&obj) && matches!(e.kind, EffectKind::Control(_)));
        let effects_before = cx.s().effects.len();
        cx.st().effects_retain(|e| e.affected != id || e.duration.holds_for(&obj));
        // An effect that ends changes the game with no event (CR 603.8).
        if cx.s().effects.len() < effects_before {
            cx.state_changed();
        }
        // A control-changing effect that ended gives the permanent back as it ends (CR 613.1b), and whatever its controller
        // decides with it.
        if control {
            settle_control(cx);
        }
    }
}

/// CR 715.3c: as the active player's precombat main phase begins, that player puts a lore counter on each Saga they
/// control that has chapter abilities - "that player puts", so "if you would put one or more counters" (Innkeeper's
/// Talent, Vorinclex) applies (CR 122.6a). A turn-based action (CR 703.4f), so neither an effect's counter (Doubling
/// Season) nor one that uses the stack.
pub fn add_lore_counters(cx: &mut Cx) {
    let active = cx.s().turn.active;
    let mut lore = [0; CounterKind::COUNT];
    lore[CounterKind::Lore as usize] = 1;
    let mut placements = Vec::new();
    for id in cx.s().battlefield().to_vec() {
        if cx.s().obj(id).controller != active {
            continue;
        }
        let chars = layers::chars(cx.cards(), cx.s(), &cx.g.log, id);
        if chars.has_subtype(Subtype::Saga)
            && chars.abilities().any(|a| matches!(cx.cards().ability(a), AbilityDef::Triggered(t) if t.chapter > 0))
        {
            placements.push(counters::Placement { object: id, counts: lore, by: active });
        }
    }
    // "A lore counter on each Saga": one action, all of them at once (CR 715.3c, 101.4).
    counters::put_together(cx, &placements, counters::How::TurnBased);
}

/// A player gets energy counters, put by `by` (CR 107.14, 122.6), or pays them with a negative `delta` (CR 122.1).
pub fn change_energy(cx: &mut Cx, player: PlayerId, delta: i32, by: PlayerId) {
    if delta > 0 {
        counters::put_on_player(cx, player, counters::PlayerCounts { energy: delta.unsigned_abs(), ..Default::default() }, by);
        return;
    }
    pay_energy(cx, player, delta.unsigned_abs());
}

/// A player pays `n` energy counters (CR 107.14, 122.1), which they have: a cost's or an effect's payment, recorded as counters
/// taken off a player are.
pub fn pay_energy(cx: &mut Cx, player: PlayerId, n: u32) {
    counters::remove_from_player(cx, player, PlayerCounter::Energy, n);
}

/// Proliferate (CR 701.34a): the permanents on the battlefield and the players in the game that have a counter are
/// offered, battlefield order first; any number are chosen, and each gets one more of every kind it had. What each had is
/// read before any counter goes on, so one put on by a replacement effect is not "already there" for a later one. The
/// proliferating player puts them all (CR 122.6a).
///
/// The proliferate is an event replacement effects apply to first (CR 614.1a, `replace::would_proliferate`): one that
/// replaces it ("proliferate twice instead") leaves nothing of it to do here. Once done it is recorded
/// (`Event::Proliferated`), whatever was chosen - nothing, or nothing there to choose, included.
pub fn proliferate(cx: &mut Cx, player: PlayerId, source: ObjectId) -> R<()> {
    if crate::replace::would_proliferate(cx, player, source) {
        return Ok(());
    }
    let mut candidates: Vec<Target> = cx
        .s()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| cx.s().obj(id).has_counters())
        .map(Target::Object)
        .collect();
    for p in cx.s().seats() {
        let pl = cx.s().player(p);
        if !pl.lost && (pl.poison() > 0 || pl.energy() > 0 || pl.experience() > 0 || pl.rad() > 0 || pl.contract() > 0) {
            candidates.push(Target::Player(p));
        }
    }
    if candidates.is_empty() {
        cx.emit(Event::Proliferated { player });
        return Ok(());
    }
    let ask = RequestKind::ChooseTarget { replacing: None, ability: None, label: "", slot_player: None, together: None,
        source,
        purpose: Purpose::Targets,
        count: cantrip_state::count_u32(candidates.len()),
        candidates,
        optional: true,
            least: 0,
        any_number: true, obliged: None,
    };
    let Answer::Targets(chosen) = cx.ask_core(player, ask, false)? else {
        cx.emit(Event::Proliferated { player });
        return Ok(());
    };
    // Read every recipient before any replacement runs. All kinds on one recipient are one placement, whether
    // that recipient is a permanent or a player (CR 701.34a); no sequential per-kind player applications.
    let one = |n: u32| u32::from(n > 0);
    let mut placements = Vec::new();
    let mut players = Vec::new();
    for target in chosen {
        match target {
            Target::Object(object) => placements.push(counters::Placement {
                object, counts: cx.s().obj(object).counter_array().map(|n| i32::from(n > 0)), by: player,
            }),
            Target::Player(recipient) => {
                let p = cx.s().player(recipient);
                players.push(counters::PlayerPlacement {
                    player: recipient, by: player,
                    counts: counters::PlayerCounts {
                        poison: one(p.poison()), energy: one(p.energy()), experience: one(p.experience()), rad: one(p.rad()), contract: one(p.contract()),
                    },
                });
            }
            _ => {}
        }
    }
    // The counter path shares damage's APNAP scheduling and defers every original result until all replacements
    // have been prepared, including those for players (CR 101.4, 616.1).
    counters::put_mixed_together(cx, &placements, &players, counters::How::Effect);
    cx.emit(Event::Proliferated { player });
    Ok(())
}

/// `by` taps an untapped permanent (CR 701.26a): only a live, phased-in permanent on the battlefield can become tapped.
pub fn tap(cx: &mut Cx, id: ObjectId, by: PlayerId) {
    if tap_quietly(cx, id) {
        cx.emit(Event::Tapped { permanent: id, player: by });
    }
}

/// Taps a permanent (CR 701.26a) without announcing it: whether it became tapped. For permanents tapped at once, whose
/// `Event::Tapped`s are announced together (`tap_together`, CR 603.2c).
pub fn tap_quietly(cx: &mut Cx, id: ObjectId) -> bool {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || cx.s().obj(id).tapped {
        return false;
    }
    // Becoming tapped is an event a replacement effect may watch for (CR 614.1): only a lasting one a spell or ability made
    // does (Illusionary Mask's), so none is looked for in a game with no lasting effect.
    if !cx.s().effects.is_empty() && !crate::replace::tap(cx, id) {
        return false;
    }
    cx.st().update_obj(id, |o| o.tapped = true);
    true
}

/// Taps permanents at once (CR 701.26a, 603.2c): the attackers a declaration taps (CR 508.1f), the creatures a crew, saddle or
/// teamwork cost taps, any other cost that taps several (CR 601.2h, 602.2b). Each is tapped, then what watches them sees one
/// batch of events, so a "whenever one or more creatures you control become tapped" ability triggers once. The permanents that
/// became tapped.
pub fn tap_together(cx: &mut Cx, ids: &[ObjectId], by: PlayerId) -> Vec<ObjectId> {
    tap_together_with(cx, &mut Vec::new(), ids, by)
}

/// `tap_together` for a cost whose `{T}` was paid already (CR 602.2b, 601.2h): the permanents in `pending` were tapped
/// quietly (`tap_quietly`) and are announced in the same batch as the ones tapped now, since one cost taps them at once. They
/// are announced even when none of `ids` becomes tapped, and `pending` is left empty.
pub fn tap_together_with(cx: &mut Cx, pending: &mut Vec<ObjectId>, ids: &[ObjectId], by: PlayerId) -> Vec<ObjectId> {
    tap_together_as(cx, pending, ids, |_, _| by)
}

/// `tap_together` for an effect that has each player tap permanents they control (CR 701.26a): each permanent's controller taps
/// it, not the effect's controller, so "whenever you tap an untapped creature an opponent controls" does not see an opponent tap
/// their own (Hylda of the Icy Crown, ruling 2023-09-01, Tangle Wire). Power Sink, Raiding Party.
pub fn tap_together_by_controllers(cx: &mut Cx, ids: &[ObjectId]) -> Vec<ObjectId> {
    tap_together_as(cx, &mut Vec::new(), ids, |cx, id| cx.s().obj(id).controller)
}

/// `tap_together_with`, with `by` naming the player who taps each permanent.
fn tap_together_as(cx: &mut Cx, pending: &mut Vec<ObjectId>, ids: &[ObjectId], by: impl Fn(&Cx, ObjectId) -> PlayerId) -> Vec<ObjectId> {
    let tapped: Vec<ObjectId> = ids.iter().copied().filter(|&id| tap_quietly(cx, id)).collect();
    let events: Vec<Event> = pending.drain(..).chain(tapped.iter().copied()).map(|permanent| Event::Tapped { permanent, player: by(cx, permanent) }).collect();
    if !events.is_empty() {
        cx.emit_batch(&events, None);
    }
    tapped
}

/// Marks the game as one where static abilities may apply, once an object whose card has any is made, or one that has
/// hone counters (CR 122.1j) (the layers' guard; `GameState::statics_seen`).
pub(crate) fn note_statics(cx: &mut Cx, id: ObjectId) {
    if cx.s().statics_seen {
        return;
    }
    let obj = cx.s().obj(id);
    if cx.cards().texts(cx.s(), obj).any(|c| cx.cards().statics[c.0 as usize]) || obj.counters(CounterKind::Hone) > 0 {
        cx.st().see_statics();
    }
}

/// Whether untapping `id` is possible before replacement effects (CR 118.3, 101.2, 701.26b), to pay a cost or for an effect that
/// may. Stun replaces a payable action rather than prohibiting it (CR 118.11, 122.1d), unless its counter can't be removed: then
/// nothing would come of the untap (`static_rules::stun_counter_stays`).
pub fn can_untap(q: &dyn Query, cards: &CardTable, id: ObjectId) -> bool {
    may_become_untapped(q, cards, id) && !crate::static_rules::stun_counter_stays(q, cards, id)
}

/// Whether `id` is tapped with nothing keeping it from becoming untapped: what an untap acts on, its replacements - a stun
/// counter's among them - then applied to it (CR 614.6).
fn may_become_untapped(q: &dyn Query, cards: &CardTable, id: ObjectId) -> bool {
    live(q.state(), id)
        && q.obj(id).zone.is(ZoneKind::Battlefield)
        && q.obj(id).tapped
        && !crate::static_rules::cant_become_untapped(q, cards, id)
}

/// Untaps a permanent (CR 701.26b), through the same authority as a simultaneous untap.
pub fn untap(cx: &mut Cx, id: ObjectId) {
    untap_together(cx, &[id]);
}

/// Untaps permanents simultaneously (CR 502.3, 701.26b, 603.2c), by an effect or a cost: `untap_together_in`, in no
/// untap step.
pub fn untap_together(cx: &mut Cx, ids: &[ObjectId]) {
    untap_together_in(cx, ids, None);
}

/// Untaps permanents simultaneously (CR 502.3, 701.26b, 603.2c), as part of `untap_step`'s untap step or not: all
/// prohibitions and replacements - stun counters' (CR 122.1d) and the cards' (CR 614.1a), ordered by each permanent's
/// controller where several apply (CR 616.1), the players choosing in APNAP order (CR 101.4) - are decided against the
/// same pre-event state (CR 101.2, 614.6). An untap replaced by removing counters does not untap, so cannot end a tapped
/// duration or produce an Untapped event. Only after every status/counter changes do durations/control settle and
/// triggers see one batch. Magnetic Mountain and Intruder Alarm need this same simultaneous instruction.
pub(crate) fn untap_together_in(cx: &mut Cx, ids: &[ObjectId], untap_step: Option<PlayerId>) {
    let mut plan: Vec<ObjectId> = Vec::new();
    for &id in ids {
        if !plan.contains(&id) && may_become_untapped(cx, cx.cards(), id) {
            plan.push(id);
        }
    }
    if plan.is_empty() {
        return;
    }
    // Each untap meets the effects that would replace it, nothing changing until all have (CR 614.6). The guard that keeps
    // the hot path free of replacement work: one scan for a replacement effect, and none where none is in play.
    let replaceable = crate::replace::possible(cx, None);
    let order = crate::replace::in_turn_order(cx, plan.iter().map(|&id| cx.s().obj(id).controller));
    let mut outcome: Vec<Untap> = plan.iter().map(|&permanent| Untap {
        permanent, controller: cx.s().obj(permanent).controller, untap_step, untaps: true, remove: [0; CounterKind::COUNT],
    }).collect();
    cx.at_once(|cx| {
        for n in 0..plan.len() {
            let at = order.as_ref().map_or(n, |order| order[n]);
            let u = outcome[at];
            if replaceable || cx.s().obj(u.permanent).counters(CounterKind::Stun) > 0 {
                outcome[at] = crate::replace::untap(cx, u);
            }
        }
    });
    // No intermediate status or duration change can affect another member of this event. In particular, removing a
    // stun counter may end a control duration, which must not change the remaining prohibitions or replacements.
    as_one_instruction(cx, |cx| {
        for u in &outcome {
            for (kind, &n) in CounterKind::ALL.into_iter().zip(&u.remove).filter(|&(_, &n)| n > 0) {
                counters::remove(cx, u.permanent, kind, n);
            }
            if u.untaps {
                cx.st().update_obj(u.permanent, |o| o.tapped = false);
            }
        }
    });
    let events: Vec<Event> = outcome.into_iter().filter(|u| u.untaps).map(|u| Event::Untapped { permanent: u.permanent }).collect();
    if !events.is_empty() {
        cx.emit_batch(&events, None);
    }
}

/// Exerts a permanent (CR 701.43a): it won't untap during `player`'s next untap step.
pub fn exert(cx: &mut Cx, id: ObjectId, player: PlayerId) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
        return;
    }
    cx.st().update_obj(id, |o| o.marks.exerted_by |= 1 << player.0);
    cx.emit(Event::Exerted { permanent: id, player });
}

/// Monstrosity N (CR 701.37a): a permanent that is not monstrous gets N +1/+1 counters and becomes monstrous, and what
/// watches for it triggers, told the N (CR 701.37c). `by` puts the counters: the controller of the ability that does it.
pub fn monstrosity(cx: &mut Cx, id: ObjectId, n: i32, by: PlayerId) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || cx.s().obj(id).marks.monstrous {
        return;
    }
    cx.st().update_obj(id, |o| o.marks.monstrous = true);
    counters::put(cx, id, CounterKind::PlusOne, n, by, counters::How::Effect);
    cx.emit(Event::Monstrous { permanent: id, x: n.max(0) as u32 });
}

/// A permanent becomes saddled until end of turn (CR 702.171b), and what watches for it triggers: each resolution of a saddle
/// ability does so, a permanent already saddled this turn included.
pub fn saddle(cx: &mut Cx, id: ObjectId) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
        return;
    }
    let turn = cx.s().turn.number;
    cx.st().update_obj(id, |o| o.marks.saddled_turn = turn);
    cx.emit(Event::BecameSaddled { permanent: id });
}

/// A Vehicle becomes crewed as a crew ability of it resolves (CR 702.122e), and what watches for it triggers.
pub fn crew(cx: &mut Cx, id: ObjectId) {
    if live(cx.s(), id) && cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
        cx.emit(Event::BecameCrewed { permanent: id });
    }
}

/// A permanent becomes solved (CR 720.3a): it is given the solved designation (CR 720.3b), which it keeps until it leaves
/// the battlefield, and what watches for a Case becoming solved triggers. An object that has left the battlefield is a new
/// object (CR 400.7) and becomes nothing; one already solved stays as it is, and nothing triggers.
pub fn solve(cx: &mut Cx, id: ObjectId) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || cx.s().obj(id).marks.solved {
        return;
    }
    cx.st().update_obj(id, |o| o.marks.solved = true);
    cx.emit(Event::Solved { permanent: id });
}

/// Renown N's instruction (CR 702.112a): "put N +1/+1 counters on it and it becomes renowned", for a permanent on the
/// battlefield that is not renowned. It is given the designation (CR 702.112b), which it keeps until it leaves the
/// battlefield, even if no counter could be put on it, and what watches for a creature becoming renowned triggers. One already
/// renowned stays as it is and gets nothing (CR 702.112c), and nothing triggers. `by` puts the counters: the controller of the
/// ability that does it.
pub fn renown(cx: &mut Cx, id: ObjectId, n: i32, by: PlayerId) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || cx.s().obj(id).marks.renowned {
        return;
    }
    counters::put(cx, id, CounterKind::PlusOne, n, by, counters::How::Effect);
    cx.st().update_obj(id, |o| o.marks.renowned = true);
    cx.emit(Event::Renowned { permanent: id });
}

/// Suspect a creature (CR 701.60a): a permanent on the battlefield becomes suspected until it leaves the battlefield, an
/// effect whose layer-6 grant is menace and "This creature can't block" (CR 701.60c). A suspected permanent can't become
/// suspected again (CR 701.60d), and nothing triggers then; nor does one a static ability says can't become suspected (CR
/// 101.2, `CardDef::suspect_bans`).
pub fn suspect(cx: &mut Cx, id: ObjectId) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) || Query::is_suspected(cx, id) {
        return;
    }
    if crate::static_rules::cant_become_suspected(cx, cx.cards(), id) {
        return;
    }
    Game::add_effect(cx, id, id, EffectKind::Suspected, Duration::Indefinite);
    cx.emit(Event::Suspected { permanent: id });
}

/// A permanent stops being suspected (CR 701.60a: "until a spell or ability causes it to no longer be suspected"): the
/// suspected designation is removed, and with it the menace and "This creature can't block" it gave (CR 701.60c). One that is
/// not suspected is unchanged, and it can be suspected again later (CR 701.60d only bars it while it is).
pub fn unsuspect(cx: &mut Cx, id: ObjectId) {
    let effects_before = cx.s().effects.len();
    cx.st().effects_retain(|e| !(e.affected == id && e.kind == EffectKind::Suspected));
    // An effect that ends changes the game with no event (CR 603.8).
    if cx.s().effects.len() < effects_before {
        cx.state_changed();
    }
}

/// `creatures` are no longer goaded (CR 701.15a): the goad effects on them end together.
pub fn end_goads(cx: &mut Cx, creatures: &[ObjectId]) {
    let over = |e: &ContinuousEffect| e.kind == EffectKind::Goaded && creatures.contains(&e.affected);
    if cx.s().effects.iter().any(over) {
        cx.st().effects_retain(|e| !over(e));
        // An effect that ends changes the game with no event (CR 603.8).
        cx.state_changed();
    }
}

/// Two creatures fight (CR 701.14a), or several pairs at the same time (`Game::fight_together`): each deals damage equal to its power to
/// the other, all of it at once, as one event (CR 120.2; not combat damage, CR 701.14d). A creature that fights itself deals damage to
/// itself equal to twice its power (CR 701.14c). A pair does nothing unless both are creatures on the battlefield (CR 701.14b). That
/// each of them fought is told first (`Event::Fought`), while all are still there.
pub fn fight(cx: &mut Cx, pairs: &[(ObjectId, ObjectId)]) -> DamageResult {
    // The power of a creature on the battlefield, none of anything else.
    let power = |cx: &Cx, id: ObjectId| {
        if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
            return None;
        }
        let chars = layers::chars(cx.cards(), cx.s(), &cx.g.log, id);
        chars.is(CardType::Creature).then(|| chars.power.unwrap_or(0).max(0) as u32)
    };
    let mut fought = Vec::with_capacity(pairs.len() * 2);
    let mut hits = Vec::with_capacity(pairs.len() * 2);
    for &(first, second) in pairs {
        let (Some(a), Some(b)) = (power(cx, first), power(cx, second)) else { continue };
        fought.push(Event::Fought { creature: first, other: second });
        if first == second {
            hits.push((first, Target::Object(first), a.saturating_mul(2)));
        } else {
            fought.push(Event::Fought { creature: second, other: first });
            hits.extend([(first, Target::Object(second), a), (second, Target::Object(first), b)]);
        }
    }
    if fought.is_empty() {
        return DamageResult::default();
    }
    cx.emit_batch(&fought, None);
    damage_together_result(cx, &hits, false)
}

/// Creates tokens attacking, tapped when `tapped` (CR 508.4): they enter together attacking `defender` without
/// having been declared as attackers, so no "whenever attacks" ability sees them. Outside combat they are only tokens.
pub fn create_tokens_attacking(cx: &mut Cx, tokens: &[(CardId, PlayerId)], tapped: bool, defender: Target) -> R<Vec<ObjectId>> {
    create_tokens_batch_attacking(cx, tokens, tapped, None, &[], Some(defender))
}

/// Puts a card onto the battlefield tapped and attacking `defender` (CR 508.4): ninjutsu's "put this card onto the
/// battlefield from your hand tapped and attacking". Outside combat it is only tapped. It enters with `counters` as well
/// (CR 122.6, 614.1c): Grim Reaper's finality counter.
pub fn put_onto_battlefield_attacking(cx: &mut Cx, object: ObjectId, controller: PlayerId, defender: Target, counters: &[(CounterKind, i32)]) -> R<ObjectId> {
    // Thousand-Faced Shadow and Fallen Shinobi use this ninjutsu path.
    Ok(put_all_onto_battlefield_attacking(cx, &[(object, defender)], controller, counters)?.first().copied().unwrap_or(object))
}

/// Puts a card onto the battlefield untapped and attacking `defender` (CR 508.4): "put it onto the battlefield attacking", with no
/// "tapped" (Senu, Keen-Eyed Protector). Outside combat, or with nothing to attack, it only enters.
pub fn put_onto_battlefield_untapped_and_attacking(cx: &mut Cx, object: ObjectId, controller: PlayerId, defender: Target) -> R<ObjectId> {
    let entered = put_onto_battlefield_into(cx, Vec::new(), &[(object, controller, false)], ZoneReason::Other, &[], None, None, &[(object, defender)], &[])?;
    Ok(entered.first().copied().unwrap_or(object))
}

/// `put_onto_battlefield_attacking` for several objects at once (CR 101.4), each tapped and attacking its own defender: The
/// Neutrinos' creature, when it was a merged permanent (CR 731.3c). Each is attacking before its arrival is observed (CR
/// 603.6a, 508.4). The permanents that entered.
pub fn put_all_onto_battlefield_attacking(cx: &mut Cx, attacking: &[(ObjectId, Target)], controller: PlayerId, counters: &[(CounterKind, i32)]) -> R<Vec<ObjectId>> {
    let objects: Vec<(ObjectId, PlayerId, bool)> = attacking.iter().map(|&(id, _)| (id, controller, true)).collect();
    put_onto_battlefield_into(cx, Vec::new(), &objects, ZoneReason::Other, counters, None, None, attacking, &[])
}

/// An attacking creature attacks `defender` from now on (`Game::set_attack_target`; Tuvok, Chief Tactical Officer's
/// "reselect which player or permanent that creature is attacking"), and its band with it (CR 702.22d).
pub fn set_attack_target(cx: &mut Cx, attacker: ObjectId, defender: Target) {
    // Its defending player once it attacks that (CR 508.5), and it must be something its controller could attack at all
    // (CR 508.4a): an opponent, or a planeswalker or battle of one.
    let Some(defending) = defending_player_of(cx.s(), defender) else { return };
    let Some(&current) = cx.s().attackers.iter().find(|a| a.id == attacker) else { return };
    let controlling = cx.s().obj(attacker).controller;
    if current.target == defender || !cx.could_enter_attacking(controlling, defender) {
        return;
    }
    let attacked_as = defender.object().map_or(TypeSet::NONE, |d| attackable_types(&cx.chars(d)));
    // All creatures in an attacking band attack the same player, planeswalker or battle (CR 702.22d), so reselecting a
    // member reselects the band.
    let band = current.band;
    let mut attackers = cx.s().attackers.clone();
    let mut assignments = Vec::new();
    for a in attackers.iter_mut() {
        if a.id == attacker || (band != 0 && a.band == band) {
            a.target = defender;
            a.defending = defending;
            a.attacked_as = attacked_as;
            a.planeswalker_gone = false;
            assignments.push(Event::AttackAssigned { attacker: a.id, defender, defending });
        }
    }
    cx.st().set_attackers(attackers);
    for assignment in assignments { cx.record(assignment); }
}

/// Permanents just put onto the battlefield attacking `defender` become attacking creatures (CR 506.3, 508.4), not declared
/// as attackers, so no "whenever ... attacks" sees them; one that entered during the declare blockers step or later is
/// unblocked (CR 508.4d). Each one that the rules keep out of combat only enters: outside a combat with attackers declared
/// (`TurnState::attacked`), one that is not a creature or is also a battle (CR 506.3a, 506.3f), or is controlled by a
/// player other than the attacking player (CR 506.3b), and all of them when `defender` can no longer be attacked
/// (CR 506.3c, 508.4a: a player not in the game, a planeswalker or battle no longer on the battlefield, no longer one, or
/// no longer controlled or protected by a defending player).
pub fn enter_attacking(cx: &mut Cx, entered: &[ObjectId], defender: Target) {
    if !cx.s().turn.attacked {
        return;
    }
    let attacking = cx.s().turn.active;
    // Its defending player (CR 508.5): the player attacked, or the controller or protector of the permanent.
    let Some(defending) = defending_player_of(cx.s(), defender).filter(|_| cx.could_enter_attacking(attacking, defender)) else {
        return;
    };
    // What it is attacked as (CR 506.4e): what the permanent is now; nothing, for a player.
    let attacked_as = defender.object().map_or(TypeSet::NONE, |d| attackable_types(&cx.chars(d)));
    let mut attackers = cx.s().attackers.clone();
    let mut assignments = Vec::new();
    for &id in entered {
        if !eligible_to_enter_attacking(cx, id) {
            continue;
        }
        attackers.push(Attacker::new(id, defender, defending, attacked_as));
        assignments.push(Event::AttackAssigned { attacker: id, defender, defending });
    }
    if !assignments.is_empty() {
        cx.st().set_attackers(attackers);
        for assignment in assignments { cx.record(assignment); }
    }
}

/// `enter_attacking` for tokens created together with an entry each (`create_tokens_attacking_each`, CR 508.4). `places[i]`
/// is the entry `created[i]` is one of "those tokens" for, or that a replacement added it for (Chatterfang's "that many"
/// Squirrels, `PlusCount::ForTheGroup`), through `replace::token_batch`; none for a token a replacement added for the
/// whole event. The first token made for an entry attacks its defender, as the effect says. A further one a replacement made
/// for it (Doubling Season, Chatterfang) attacks the defender too when the effect names exactly one ("attacking that
/// opponent"), and otherwise what its controller chooses among what the entry allows ("that player or a planeswalker they
/// control"). One a replacement added for the event (Quina's Frog) is made for no entry, so the effect specifies nothing it attacks: its controller
/// chooses among everything it could (`enter_attacking_by_choice`). Each choice is made as the token enters, before its
/// entry is matched (CR 603.6a).
fn enter_attacking_each(cx: &mut Cx, created: &[ObjectId], places: &[Option<usize>], entries: &[EntersAttacking]) {
    let mut first = vec![true; entries.len()];
    let mut by_defender: Vec<(Target, Vec<ObjectId>)> = Vec::new();
    let mut added: Vec<ObjectId> = Vec::new();
    for (&id, &place) in created.iter().zip(places) {
        let Some(entry) = place.and_then(|place| entries.get(place).map(|entry| (place, entry))) else {
            added.push(id);
            continue;
        };
        let (place, entry) = entry;
        let defender = if std::mem::replace(&mut first[place], false) || entry.others.is_empty() {
            entry.defender
        } else {
            if !eligible_to_enter_attacking(cx, id) {
                continue;
            }
            let controller = cx.s().obj(id).controller;
            let candidates: Vec<Target> = entry.others.iter().copied().filter(|&t| cx.could_enter_attacking(controller, t)).collect();
            match choose_entering_combat(cx, id, controller, candidates, ATTACKS) {
                Some(defender) => defender,
                None => continue,
            }
        };
        match by_defender.iter_mut().find(|(t, _)| *t == defender) {
            Some((_, ids)) => ids.push(id),
            None => by_defender.push((defender, vec![id])),
        }
    }
    for (defender, ids) in by_defender {
        enter_attacking(cx, &ids, defender);
    }
    enter_attacking_by_choice(cx, &added);
}

/// What a permanent entering attacking is asked (`choose_entering_combat`).
const ATTACKS: &str = "Choose what it attacks as it enters attacking: a player, a planeswalker or a battle.";

/// What a permanent entering attacking attacks, or the attacker one entering blocking blocks, chosen by its controller among
/// `candidates` (CR 508.4, 509.4), `label` saying which: asked only when there is a choice, and the first candidate when the
/// question cannot be answered yet, the run going on and being replayed with the answer (`Cx::ask_rule`, as the graveyard order is).
/// None when there is nothing to attack or block.
pub(crate) fn choose_entering_combat(cx: &mut Cx, id: ObjectId, controller: PlayerId, candidates: Vec<Target>, label: &'static str) -> Option<Target> {
    match candidates[..] {
        [] => None,
        [only] => Some(only),
        _ => {
            let first = candidates[0];
            let ask = RequestKind::ChooseTarget { replacing: None, ability: None,
                label,
                slot_player: None,
                together: None,
                source: id,
                purpose: Purpose::EnterAttacking,
                candidates,
                optional: false,
                least: 1,
                count: 1,
                any_number: false, obliged: None,
            };
            match cx.ask_rule(controller, ask) {
                Ok(Some(Answer::Targets(t))) => Some(t.first().copied().unwrap_or(first)),
                _ => Some(first),
            }
        }
    }
}

/// CR 506.3a-b,f: only a creature controlled by the attacking player can join this combat.
fn eligible_to_enter_attacking(cx: &Cx, id: ObjectId) -> bool {
    if !cx.s().turn.attacked || !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield)
        || cx.s().obj(id).controller != cx.s().turn.active {
        return false;
    }
    let chars = cx.chars(id);
    chars.is(CardType::Creature) && !chars.is(CardType::Battle)
}

/// Permanents a replacement has arrive attacking (CR 614.1c, 508.4): its "instead it enters tapped and attacking" names no
/// defender, so each attacks what its controller chooses as it arrives (`Query::enter_attacking_targets`) - asked only when there is a choice, as the effect
/// that names one asks (`cantrip_mechanics::combat::choose_attack_target`), and the first candidate when the question cannot
/// be answered yet, the run going on and being replayed with the answer (`Cx::ask_rule`, as the graveyard order is). A
/// permanent the rules keep out of combat only enters (`enter_attacking`, CR 506.3).
fn enter_attacking_by_choice(cx: &mut Cx, entered: &[ObjectId]) {
    for &id in entered {
        if !eligible_to_enter_attacking(cx, id) {
            continue;
        }
        let controller = cx.s().obj(id).controller;
        let candidates = cx.enter_attacking_targets(controller);
        let Some(defender) = choose_entering_combat(cx, id, controller, candidates, ATTACKS) else { continue };
        enter_attacking(cx, &[id], defender);
    }
}

/// Settles one phased-out permanent from layer 2's order (`layers::control_order`): settled only where the rules ask who
/// controls it though it is treated as not existing (CR 800.4a, 702.26n: a player leaving).
fn settle_controller(cx: &mut Cx, id: ObjectId) -> bool {
    match control_settled(cx).order.into_iter().find(|&(of, _, _)| of == id) {
        Some((_, controller, by_effect)) => write_controller(cx, id, controller, by_effect),
        None => false,
    }
}

/// Writes what layer 2 made of a permanent's controller: `controller`, given by a control-changing effect or not. The
/// controller it had before any did is kept beside it (`Marks::control_base`). Whether its controller changed.
fn write_controller(cx: &mut Cx, id: ObjectId, controller: PlayerId, by_effect: bool) -> bool {
    let obj = cx.s().obj(id).clone();
    let base = obj.marks.control_base.unwrap_or(obj.controller);
    let control_base = by_effect.then_some(base);
    if controller == obj.controller && control_base == obj.marks.control_base {
        return false;
    }
    let turn = cx.s().turn.number;
    cx.st().update_obj(id, |o| {
        o.marks.control_base = control_base;
        if o.controller != controller {
            o.controller = controller;
            o.controlled_since = turn;
            // A Ring-bearer stops being one as another player gains control of it (CR 701.54a), for good: it is not its
            // new controller's, and does not become its old one's again as control comes back.
            o.marks.ring_bearer = false;
        }
    });
    if controller != obj.controller {
        // It came under this player's control (CR 613.1b): what an echo ability asks of the history (CR 702.30a).
        cx.record(Event::ControlChanged { permanent: id, from: obj.controller, controller });
        // A permanent whose controller changes is removed from combat (CR 506.4): an attacking or blocking creature, and a
        // planeswalker or battle being attacked, whose attackers then attack nothing (CR 506.4c).
        remove_from_combat(cx, &[id]);
        // Another player gained control of a paired creature: it and the creature it was paired with are unpaired (CR
        // 702.95e), for good, though control come back.
        crate::pairing::unpair(cx, id);
        // "For as long as you control [it]" is over for good, though control come back (CR 611.2b).
        if cx.s().permissions.iter().any(|p| p.grant.expiry.controlled() == Some(id)) {
            cx.st().end_lapsed_permissions();
        }
        // What it hid is its new controller's to look at (CR 702.75a).
        hidden_shown_to_controller(cx, id);
    }
    controller != obj.controller
}

/// Whether the condition of an effect's "for as long as" duration (`Duration::AsLongAs`, CR 611.2b) is still true: the
/// card's own condition, asked of the effect. Any other duration holds as far as this goes.
pub fn lasting_holds(cx: &Cx, e: &cantrip_state::ContinuousEffect) -> bool {
    if !e.duration.holds_for(cx.s().obj(e.affected)) {
        return false;
    }
    match e.duration {
        Duration::AsLongAs(card, index) => cx.card(card).lasting.get(index as usize).is_none_or(|l| (l.holds)(cx, e)),
        Duration::WhileSourceTapped | Duration::WhileSourceTappedAndControlled | Duration::WhileSourceControlled => {
            live(cx.s(), e.source)
                && cx.s().obj(e.source).zone.is(ZoneKind::Battlefield)
                && (e.duration == Duration::WhileSourceControlled || cx.s().obj(e.source).tapped)
                && (e.duration == Duration::WhileSourceTapped || cx.s().obj(e.source).controller == e.controller)
        }
        _ => true,
    }
}

/// Whether this duration has a condition that can end without a zone change (CR 611.2b).
fn conditional(duration: Duration) -> bool {
    matches!(duration, Duration::AsLongAs(..) | Duration::WhileSourceTapped | Duration::WhileSourceTappedAndControlled | Duration::WhileSourceControlled | Duration::WhileTapped | Duration::WhileCounter(_))
}

/// The common source-dependent durations' uninterrupted interval (CR 611.2b). The event history is the authority for a
/// break before resolution; current tapped/control state alone cannot distinguish an untap/retap or loss/regain of control. A
/// complete condition may start again DURING this resolution: since it currently holds, its last affirmative
/// transition after its last lapse is exactly the beginning of the current full interval, including a conjunction.
/// Custom AsLongAs predicates are not reconstructed here: they still own their current-state condition only.
fn source_interval_begins(cx: &Cx, e: &cantrip_state::ContinuousEffect) -> bool {
    if !matches!(e.duration, Duration::WhileSourceTapped | Duration::WhileSourceTappedAndControlled | Duration::WhileSourceControlled) {
        return true;
    }
    // An immediate mana ability has its own declaration/cost/resolution boundaries. A nested activation must
    // never borrow the enclosing stack item's interval, or hide a lapse while paying its own costs (CR 605.3).
    let (since, tapped_since, resolution) = if cx.mana_source.is_some() {
        let Some(interval) = cx.g.mana_interval.as_ref().filter(|i| i.source == e.source) else { return true };
        (interval.since, interval.tapped_since, interval.resolution)
    } else {
        let Some(item) = cx.resolving().filter(|i| i.object == e.source) else { return true };
        (item.since, item.tapped_since, cx.s().agenda[cx.frame].log_mark)
    };
    // Core readers of the raw log must notify loop detection/layer caches just as Query::history does.
    cantrip_api::history::note_read();
    let tapped = e.duration != Duration::WhileSourceControlled;
    let controlled = e.duration != Duration::WhileSourceTapped;
    let mut lapsed = None;
    let mut began = None;
    for record in cx.g.log.iter().skip(since as usize) {
        let transition = match record.event {
            Event::Untapped { permanent } if permanent == e.source && tapped && record.serial >= tapped_since => Some(false),
            Event::Tapped { permanent, .. } if permanent == e.source && tapped && record.serial >= tapped_since => Some(true),
            Event::ControlChanged { permanent, controller, .. } if permanent == e.source && controlled => Some(controller == e.controller),
            Event::PhasedOut { permanent, .. } if permanent == e.source && (controlled || record.serial >= tapped_since) => Some(false),
            Event::PhasedIn { permanent, .. } if permanent == e.source && (controlled || record.serial >= tapped_since) => Some(true),
            Event::ZoneChange { old, from, .. } if old == e.source && from.is(ZoneKind::Battlefield) => Some(false),
            _ => None,
        };
        match transition {
            Some(false) => lapsed = Some(record.serial),
            Some(true) => began = Some(record.serial),
            None => {}
        }
    }
    lapsed.is_none_or(|end| began.is_some_and(|start| start > end && start >= resolution))
}

/// Whether an effect's duration begins as it would first apply (CR 611.2b). Source-dependent durations additionally ask
/// the history: an interval ended before resolution does not revive merely because its condition currently holds.
pub fn duration_begins(cx: &Cx, e: &cantrip_state::ContinuousEffect) -> bool {
    !matches!(e.duration, Duration::DuringControllersNextUntapSteps(0))
        && !source_departed(cx.s(), e) && lasting_holds(cx, e) && source_interval_begins(cx, e)
}

/// Whether any control-changing effect could apply, or have applied: the guard of `settle_control`, free in nearly every
/// position.
pub(crate) fn control_may_change(cx: &Cx) -> bool {
    let s = cx.s();
    let cards = cx.cards();
    s.effects.iter().any(|e| matches!(e.kind, EffectKind::Control(_)))
        || s.battlefield().iter().chain(s.zone(Zone::PHASED_OUT)).any(|&id| {
            let o = s.obj(id);
            o.marks.control_base.is_some() || (s.statics_seen && cards.texts(s, o).any(|c| cards.control_statics[c.0 as usize]))
        })
}

/// Removes `permanents` from combat (CR 506.4): an attacking creature among them stops attacking, a blocking one stops
/// blocking, and a planeswalker or battle among them being attacked stops being attacked - the creatures attacking it go on
/// attacking, attacking nothing (`Attacker::target` `Target::None`), and may still be blocked; unblocked, they assign no
/// combat damage (CR 506.4c, 510.1b). Their defending player stays who it was (CR 508.5, `Attacker::defending`). The one
/// place combat forgets a permanent: leaving the battlefield, phasing out, a change of controller or protector,
/// regeneration.
pub(crate) fn remove_from_combat(cx: &mut Cx, permanents: &[ObjectId]) {
    if permanents.is_empty() {
        return;
    }
    let removed = |id: ObjectId| permanents.contains(&id);
    let s = cx.s();
    let attacking = s.attackers.iter().any(|a| removed(a.id) || a.target.object().is_some_and(removed));
    if attacking {
        let attackers = s
            .attackers
            .iter()
            .filter(|a| !removed(a.id))
            .map(|&a| if a.target.object().is_some_and(removed) { a.attacking_nothing() } else { a })
            .collect();
        cx.st().set_attackers(attackers);
    }
    if cx.s().blocks.iter().any(|b| removed(b.blocker) || removed(b.attacker)) {
        let blocks = cx.s().blocks.iter().copied().filter(|b| !removed(b.blocker) && !removed(b.attacker)).collect();
        cx.st().set_blocks(blocks);
    }
    if cx.s().blockers.iter().any(|&id| removed(id)) {
        let blockers = cx.s().blockers.iter().copied().filter(|&id| !removed(id)).collect();
        cx.st().set_blockers(blockers);
    }
}

/// An effect makes an attacking creature blocked (CR 509.1h, 509.3c). No creature becomes a blocker, so this
/// emits the transition alone, not a per-blocker event. Dazzling Beauty and Curtain of Light print it.
pub(crate) fn set_blocked(cx: &mut Cx, attacker: ObjectId, blocked: bool) {
    if !cx.s().attackers.iter().any(|a| a.id == attacker && a.blocked != blocked) {
        return;
    }
    let mut attackers = cx.s().attackers.clone();
    for a in &mut attackers {
        if a.id == attacker { a.blocked = blocked; }
    }
    cx.st().set_attackers(attackers);
    if blocked {
        cx.emit(Event::BecameBlocked { attacker });
    } else {
        // Not the declare-blockers event: "attacks and isn't blocked" does not trigger (CR 509.3g).
        cx.state_changed();
    }
}

/// The card types a permanent can be attacked as that it has (CR 506.3): planeswalker, battle, both or neither.
pub(crate) fn attackable_types(chars: &Chars) -> TypeSet {
    TypeSet(chars.types.0 & TypeSet::of(&[CardType::Planeswalker, CardType::Battle]).0)
}

/// What a permanent being attacked as `was` (`Attacker::attacked_as`) is being attacked as now, its card types as the layers
/// have them now (`attackable_types`); none once the rules remove it from combat by its types (CR 506.4, 506.4e). Its
/// controller and protector are the ones it had (a change removes it, `remove_from_combat`).
/// - It stays as long as it keeps what it was attacked as, and a planeswalker or battle that becomes both is being attacked
///   as both (nothing removes it).
/// - One that was both: it is removed once it is neither; a planeswalker and no longer a battle stays only while it is
///   controlled by its protector - a protector it no longer has controls nothing (CR 310.9g keeps it one) - and a battle and
///   no longer a planeswalker stays (CR 506.4e).
/// - One that was only a planeswalker and is now only a battle, or only a battle and is now only a planeswalker, has
///   stopped being what it was attacked as, and is removed (CR 506.4); it was never both, so CR 506.4e is not about it.
fn attacked_as_now(cx: &Cx, id: ObjectId, was: TypeSet) -> Option<TypeSet> {
    let now = attackable_types(&cx.chars(id));
    let both = TypeSet::of(&[CardType::Planeswalker, CardType::Battle]);
    let stays = if now == TypeSet::NONE {
        false
    } else if now == was || now == both {
        true
    } else if was == both {
        // CR 506.4e.
        let obj = cx.s().obj(id);
        !now.has(CardType::Planeswalker) || obj.marks.protector == Some(obj.controller)
    } else {
        false
    };
    stays.then_some(now)
}

/// Combat as the card types the layers give its permanents now say (CR 506.4), settled the moment they change, for good:
/// - an attacking or blocking creature that has stopped being a creature is removed from combat - it stops attacking or
///   blocking (and the blocks it was in end), though it become a creature again before combat damage;
/// - a planeswalker or battle being attacked that has stopped being what it is attacked as is removed from combat (CR
///   506.4e): the creatures attacking it attack nothing from then on (CR 506.4c), though it become one again. One that
///   stays has what it is now attacked as recorded (`attacked_as_now`).
///
/// The two are apart (CR 506.4d): a blocking creature that is also a planeswalker being attacked and stops being a
/// creature is still attacked, and one that stops being a planeswalker is still blocking. Asked wherever characteristics
/// may have changed - at every event and every effect begun (`settle_lasting_and_control`), and at every change with no
/// event (`Cx::state_changed`). Free while nothing attacks.
pub(crate) fn settle_combat(cx: &mut Cx) {
    let s = cx.s();
    if s.attackers.is_empty() && s.blockers.is_empty() {
        return;
    }
    let creature = |id: ObjectId| cx.chars(id).is(CardType::Creature);
    let mut changed = false;
    let mut attackers: Vec<Attacker> = Vec::with_capacity(s.attackers.len());
    for &a in &s.attackers {
        if !creature(a.id) {
            changed = true;
            continue;
        }
        let next = match a.target {
            Target::Object(id) => match attacked_as_now(cx, id, a.attacked_as) {
                Some(now) => Attacker { attacked_as: now, ..a },
                None => a.attacking_nothing(),
            },
            _ => a,
        };
        changed |= next != a;
        attackers.push(next);
    }
    let kept = |b: &&Block| attackers.iter().any(|a| a.id == b.attacker) && creature(b.blocker);
    let blocks: Option<Vec<Block>> = (s.blocks.iter().filter(kept).count() != s.blocks.len()).then(|| s.blocks.iter().filter(kept).copied().collect());
    let blockers: Option<Vec<ObjectId>> = s.blockers.iter().any(|&id| !creature(id)).then(|| s.blockers.iter().copied().filter(|&id| creature(id)).collect());
    if changed {
        cx.st().set_attackers(attackers);
    }
    if let Some(blocks) = blocks {
        cx.st().set_blocks(blocks);
    }
    if let Some(blockers) = blockers {
        cx.st().set_blockers(blockers);
    }
}

/// Settles at once what continuous effects say of control (CR 613.1b) and of "for as long as" durations (CR 611.2b), as
/// each event happens rather than only as the state-based actions are next checked: an Aura that gave control leaving or
/// moving, a condition turning false partway through a resolution. Before an event's triggers are looked for (`Cx::emit`),
/// so an ability triggering on it, and whatever the resolution reads next, sees the controller the effects now give.
pub fn settle_at_once(cx: &mut Cx) {
    if cx.s().settle_held.get() > 0 {
        return;
    }
    settle_lasting_and_control(cx);
}

/// Ends the "for as long as" effects whose condition is false (CR 611.2b) and settles control (CR 613.1b), again and again
/// while either changes anything: a change of control can end an effect "for as long as you control [it]", whose end
/// changes control again. It ends, as each round but the last ends an effect or changes nothing. Whether anything changed.
/// The effects "for as long as [their source] remains on the battlefield" whose source has gone end first: no change of
/// control moves a permanent, so they end once.
pub fn settle_lasting_and_control(cx: &mut Cx) -> bool {
    takeback::settled(cx, Rule::Lasting, |cx| lasting_and_control_rounds(cx, settle_control))
}

/// The rounds of `settle_lasting_and_control`, control settled each round by `control` (`settle_control`, or a player's
/// leaving's record-only `settle_control_recorded`, `leave_game`).
fn lasting_and_control_rounds(cx: &mut Cx, mut control: impl FnMut(&mut Cx) -> bool) -> bool {
    let mut changed = end_departed_sources(cx);
    changed |= attached_copies(cx);
    // Each round that goes on ended an effect; there are no more rounds than effects, and one to see nothing more changes.
    for _ in 0..=cx.s().effects.len() {
        let lasting = cx.s().effects.iter().any(|e| conditional(e.duration));
        let ended = lasting && end_lapsed_conditions(cx);
        let moved = control_may_change(cx) && control(cx);
        changed |= ended || moved;
        if !ended && !(moved && lasting) {
            break;
        }
    }
    settle_combat(cx);
    crate::pairing::settle(cx);
    crate::hand_visibility::sync(cx);
    crate::world::sync(cx);
    crate::given::sync(cx);
    changed
}

/// "Enchanted creature is a copy of the chosen creature" (CR 613.2a, `EffectKind::AttachedIsCopy`): begins the copy effect on what each
/// such Aura is attached to, wherever it should be a copy and is not one by that Aura already. It is a static ability's, so it has the
/// Aura's timestamp (CR 613.7a), a new one only where the Aura became attached (CR 613.7e): one that phases in applies under the copy
/// effects begun since. The effect ends as any other "for as long as" effect does (`end_lapsed_conditions`). Whether any began.
fn attached_copies(cx: &mut Cx) -> bool {
    let mut began = false;
    for at in 0..cx.s().effects.len() {
        let effect = &cx.s().effects[at];
        let aura = effect.affected;
        let EffectKind::AttachedIsCopy { values, lasts } = effect.kind else { continue };
        let Some(host) = cx.attached_to(aura) else { continue };
        let timestamp = cx.s().obj(aura).timestamp;
        let copies = |e: &ContinuousEffect| {
            e.source == aura && e.affected == host && e.timestamp == timestamp && matches!(e.kind, EffectKind::RestoreCopy { .. })
        };
        if !cx.s().effects.iter().any(copies) {
            began |= become_copy_of(cx, aura, host, values, lasts, timestamp);
        }
    }
    if began {
        // Its characteristics changed with no event (CR 707.2, 603.8).
        cx.state_changed();
    }
    began
}

/// Runs `f` as one instruction (CR 608.2c): what continuous effects say of control and "for as long as" durations is
/// settled once it has finished, not between its parts - the two halves of an exchange of control (CR 701.12a) leave no
/// moment in which a player controls neither permanent.
pub fn as_one_instruction<T>(cx: &mut Cx, f: impl FnOnce(&mut Cx) -> T) -> T {
    let held = cx.s().settle_held.get();
    cx.s().settle_held.set(held.saturating_add(1));
    // Lowered again however the instruction ends: a host that catches a panic goes on with the game.
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&mut *cx)));
    cx.s().settle_held.set(held);
    let done = match done {
        Ok(done) => done,
        Err(panic) => std::panic::resume_unwind(panic),
    };
    if held == 0 {
        settle_at_once(cx);
        crate::library_visibility::sync(cx);
    }
    done
}

/// Whether an effect's "for as long as [its source] remains on the battlefield" duration (`Duration::WhileSourceOnBattlefield`,
/// CR 611.2b) is over: its source is no longer the permanent it was (CR 400.7), or is phased out, which the duration can no
/// longer see (CR 702.26f). Any other duration is not, as far as this goes.
pub fn source_departed(s: &cantrip_state::GameState, e: &cantrip_state::ContinuousEffect) -> bool {
    e.duration == Duration::WhileSourceOnBattlefield && !(live(s, e.source) && s.obj(e.source).zone.is(ZoneKind::Battlefield))
}

/// Ends each effect "for as long as [its source] remains on the battlefield" whose source has left it or phased out (CR
/// 611.2b, 702.26f), the moment it has, as each event happens (`settle_at_once`): not only as the state-based actions are
/// next checked, which no cost being paid (CR 601.2h) or resolution (CR 608.2) waits for. A control-changing effect that
/// ends gives its permanent back with the next `settle_control`. Whether any ended.
pub fn end_departed_sources(cx: &mut Cx) -> bool {
    let s = cx.s();
    if !s.effects.iter().any(|e| source_departed(s, e)) {
        return false;
    }
    let keep: Vec<bool> = s.effects.iter().map(|e| !source_departed(s, e)).collect();
    cx.st().effects_keep(&keep);
    // An effect that ends changes the game with no event (CR 603.8).
    cx.state_changed();
    true
}

/// Ends each effect whose "for as long as [condition]" duration (`Duration::AsLongAs`) is no longer true (CR 611.2b), as
/// each event happens and as the state-based actions are checked (`settle_at_once`): it is over for good, though the
/// condition become true again. A control-changing effect that ends gives its permanent back with the next
/// `settle_control`. Whether any ended.
pub fn end_lapsed_conditions(cx: &mut Cx) -> bool {
    if !cx.s().effects.iter().any(|e| conditional(e.duration)) {
        return false;
    }
    let keep: Vec<bool> = cx.s().effects.iter().map(|e| lasting_holds(cx, e)).collect();
    if keep.iter().all(|&k| k) {
        return false;
    }
    let effects_before = cx.s().effects.len();
    cx.st().effects_keep(&keep);
    // An effect that ends changes the game with no event (CR 603.8).
    if cx.s().effects.len() < effects_before {
        cx.state_changed();
    }
    true
}

/// What layer 2 makes of every permanent's controller (`layers::control_order`), with the control-changing effects no player
/// may have applied waiting (CR 101.2): an effect that has never applied to a permanent on the battlefield
/// (`Marks::control_applied`) and would give control of it to a player who can't gain control of it
/// (`static_rules::cant_gain_control`, judged on the game as it is, before any change) doesn't apply to it - it began, and
/// applies once nothing forbids it - and the order is made with it left out, as what reads that permanent's controller reads
/// it as the effects that do apply leave it. "Can't gain control" forbids an effect being applied, the moment it would pass
/// control, and nothing else: a permanent another player already controls is not "theirs" to protect, control coming back
/// to the protecting player is theirs to gain, and an effect that applies goes on applying, so one ending gives the
/// permanent back to whoever the effects still applying (or none) leave it with - its owner, or an older effect's player
/// (Guardian Beast, the owner's ruling of 2026-12-04). Free while no controller would change.
pub(crate) fn control_settled(cx: &Cx) -> layers::ControlOrder {
    let s = cx.s();
    layers::control_order_waiting(cx.cards(), s, &cx.g.log, &|id, to| {
        let o = s.obj(id);
        o.zone.is(ZoneKind::Battlefield) && o.controller != to && crate::static_rules::cant_gain_control(cx, cx.cards(), id, to)
    })
}

/// Settles the controller of every permanent (CR 613.1b, layer 2) as layer 2's order says (`control_settled`): the
/// control-changing effects in timestamp order unless one depends on another (CR 613.8) - one permanent's controller can
/// decide whom another's effect gives control to (an Aura's controller), and that is a dependency, not a repetition. Whether
/// any controller changed, or a permanent was exiled because no one is left to control it (CR 800.4c, `left_without_a_player`).
/// Free while no control-changing effect applies and no permanent's control was ever changed.
pub fn settle_control(cx: &mut Cx) -> bool {
    if !control_may_change(cx) {
        return false;
    }
    takeback::settled(cx, Rule::Control, control_settles)
}

/// `settle_control`, where a controller may change.
fn control_settles(cx: &mut Cx) -> bool {
    let start = cx.g.log.len();
    let (changed, before) = settle_control_recorded(cx, true);
    if changed {
        // The changes of control layer 2 made at once happened together (CR 603.2c): what they trigger ("when you lose
        // control of [it]", CR 603.2) is looked for once every permanent's controller is settled.
        let events: Vec<Event> =
            cx.g.log[start..].iter().map(|r| r.event).filter(|e| matches!(e, Event::ControlChanged { .. })).collect();
        let before = before.as_ref().map(|(battlefield, then)| crate::settle::Before { battlefield, then, seen_by_all: &[] });
        collect_control_changes(cx, &events, before, start);
    }
    // CR 800.4c: "This is not a state-based action. It happens as soon as the control-changing effect ends." What a player
    // controls who is only now leaving stays theirs until `leave_game` exiles it, once their own objects have left (CR 800.4a).
    let mut without = left_without_a_player(cx);
    without.retain(|&id| cx.s().in_game(cx.s().obj(id).controller));
    if without.is_empty() {
        return changed;
    }
    let moves: Vec<Moving> = without.into_iter().map(|id| Moving::to(id, Zone::exile(cx.s().obj(id).owner))).collect();
    move_together(cx, &moves, ZoneReason::Exile);
    true
}

/// The permanents no player in the game controls, to be exiled (CR 800.4a, 800.4c): those the effects that apply give to no
/// one, whose controller without them has left the game. Each keeps the controller it had until it is exiled: it doesn't
/// change to the control of a player who has left (CR 800.4b). One phased out is among them once the effect that gave its
/// control has ended (CR 702.26n), which an Aura that phased out with it has not: it phases in with it (CR 702.26g).
fn left_without_a_player(cx: &Cx) -> Vec<ObjectId> {
    let s = cx.s();
    if s.players.iter().all(|p| !p.lost) {
        return Vec::new();
    }
    let held_by_an_aura = |id: ObjectId| {
        s.zone(Zone::PHASED_OUT).iter().map(|&a| s.obj(a)).any(|a| {
            a.attached_to == Some(id) && s.in_game(a.controller) && cx.cards().texts(s, a).any(|c| cx.cards().control_statics[c.0 as usize])
        })
    };
    control_settled(cx)
        .order
        .into_iter()
        .filter(|&(id, controller, _)| !s.in_game(controller) && !(s.obj(id).zone.is(ZoneKind::PhasedOut) && held_by_an_aura(id)))
        .map(|(id, _, _)| id)
        .collect()
}

/// What the changes of control `events` trigger (CR 603.2c), recorded from `start` on. The changes of control are what an
/// effect beginning or ending made, not an instruction of their own: looking for their triggers leaves standing what the
/// resolution has changed with no event and not yet said the end of (`StateCheck`) - judged again where the card says its
/// instruction ends - so a second change after them with nothing said between is still found (`Cx::unsaid`).
fn collect_control_changes(cx: &mut Cx, events: &[Event], before: Option<crate::settle::Before>, start: usize) {
    let said = cx.g.check;
    crate::settle::collect_batch(cx, events, before, start);
    let check = &mut cx.g.check;
    check.due |= said.due;
    check.open |= said.open;
    check.done |= said.done;
    check.judged = said.judged;
}

/// The rounds of `settle_control`, each change of control recorded and nothing looked for yet: whether any controller
/// changed, and, where `look_back` asks for it, the board just before the first change, which an ability that triggers on
/// losing control looks back on (CR 603.10d).
fn settle_control_recorded(cx: &mut Cx, look_back: bool) -> (bool, Option<(Vec<ObjectId>, crate::settle::Then)>) {
    let mut before = None;
    let mut changed = false;
    // A change of control a "can't gain control" held can be let go by the changes made with it - the permanent that
    // forbade it changing hands - so control is settled again while a held change is among changes made; each round but
    // the last changes a controller and holds one, and no more can be held than there are permanents.
    for _ in 0..=cx.s().battlefield().len() {
        let layers::ControlOrder { order, applied, waiting: held } = control_settled(cx);
        // The board just before the changes, which an ability that triggers on losing control looks back on (CR 603.10d).
        let moving = order.iter().any(|&(id, controller, _)| cx.s().obj(id).zone.is(ZoneKind::Battlefield) && cx.s().obj(id).controller != controller);
        if moving && look_back && before.is_none() {
            before = Some((cx.s().battlefield().to_vec(), crate::settle::Then::now(cx)));
        }
        let mut round = false;
        for (id, controller, by_effect) in order {
            // None goes to a player who has left the game (CR 800.4b): it is exiled instead (`left_without_a_player`).
            if cx.s().obj(id).zone.is(ZoneKind::Battlefield) && cx.s().in_game(controller) {
                round |= write_controller(cx, id, controller, by_effect);
            }
        }
        // The effects that applied to a permanent have applied for good: no "can't gain control" stops them from now on.
        for (id, timestamp) in applied {
            cx.st().update_obj(id, |o| o.marks.control_applied = timestamp);
        }
        changed |= round;
        if !(round && held) {
            break;
        }
    }
    (changed, before)
}

/// A permanent becomes a copy of something for `duration` (CR 707.2, 611.2b): its copiable values are `values` (exceptions
/// the effect states included) from now on, and when the effect ends - however it ends - they are what the copy effects
/// still on it make them, in timestamp order (CR 613.2a, 613.7; `GameState::effect_remove` undoes it). It stays the same
/// object, with its counters, damage, status and attachments (CR 707.2). Nothing if it is not on the battlefield, and
/// nothing if its duration is already over as it would begin (CR 611.2b), as for any other continuous effect.
pub fn become_copy(cx: &mut Cx, source: ObjectId, id: ObjectId, values: Copiable, duration: Duration) {
    if !live(cx.s(), id) || !cx.s().obj(id).zone.is(ZoneKind::Battlefield) {
        return;
    }
    let timestamp = cx.st().timestamp();
    become_copy_of(cx, source, id, values, duration, timestamp);
    // Its characteristics changed with no event (CR 707.2, 603.8).
    cx.state_changed();
}

/// Whether the copy effect began: not one whose duration is over already (`duration_begins`).
fn become_copy_of(cx: &mut Cx, source: ObjectId, id: ObjectId, values: Copiable, duration: Duration, timestamp: u32) -> bool {
    let controller = cx.s().obj(source).controller;
    let effect = cantrip_state::ContinuousEffect {
        source,
        controller,
        timestamp,
        affected: id,
        kind: EffectKind::RestoreCopy { prior: None, entered: false },
        duration,
        words: Words::NONE,
    };
    if !duration_begins(cx, &effect) {
        return false;
    }
    crate::given::covered(cx, id);
    cx.st().copy_effect_begin(effect, values);
    note_statics(cx, id);
    true
}

/// An effect states that a player loses the game (CR 104.3e): they leave it at once, and if one player is left, that player
/// has won (CR 104.2a).
/// A player who "can't lose the game" (Platinum Angel, CR 104.3) does not, and an effect may replace the loss (CR 614.1a: Stunning
/// Reversal).
pub fn lose_game(cx: &mut Cx, player: PlayerId) {
    lose_game_together(cx, &[player]);
}

/// `lose_game` of several players at once: who can't lose is asked of the game before any of them has lost, and the rest leave
/// it together. If that is every player left, the game is a draw (CR 104.4a). The losses are one event: each that an effect
/// replaces (`replace::would_lose`) does not happen, and what the effect does instead is done once the others have.
pub fn lose_game_together(cx: &mut Cx, players: &[PlayerId]) {
    if cx.s().is_over() {
        return;
    }
    let losses: Vec<(PlayerId, LossReason)> = players
        .iter()
        .copied()
        .filter(|&p| !cx.s().player(p).lost && !crate::static_rules::doesnt_lose(&*cx, cx.cards(), p, LossReason::Effect))
        .map(|p| (p, LossReason::Effect))
        .collect();
    if losses.is_empty() {
        return;
    }
    replace::event(cx, |cx| {
        let lost: Vec<(PlayerId, LossReason)> = losses.into_iter().filter(|&(p, reason)| !replace::would_lose(cx, p, reason)).collect();
        if !lost.is_empty() {
            leave_having_lost(cx, &lost);
        }
    });
}

/// An effect states that the game is a draw (CR 104.4c): it ends at once, with no winner and no loser. Nothing stops it:
/// "can't lose the game" and "can't win the game" (CR 104.3, Platinum Angel) are about losing and winning, and in a draw
/// nobody does either. Cantrip plays no limited range of influence (CR 104.4e), so the draw is the whole game's.
pub fn draw_game(cx: &mut Cx) {
    if cx.s().is_over() {
        return;
    }
    end_game(cx, Outcome::Draw);
    cx.record(Event::GameDrawn { reason: DrawReason::Effect });
}

/// A player concedes (CR 104.3a): they lose and leave the game at once, which nothing prevents ("can't lose the game" does not
/// stop it); the monarch and the initiative pass on (CR 726.4, 727.4) and their objects leave (CR 800.4a).
/// Conceding is a player's action (CR 104.3a), so it breaks the run of passes: every player still in passes again, with what
/// the concession caused, before the top of the stack resolves or the step ends (CR 117.4; the owner's ruling, 2026-11-05).
pub fn concede(cx: &mut Cx, player: PlayerId) {
    if cx.s().player(player).lost || cx.s().is_over() {
        return;
    }
    cx.st().update_turn(|t| t.passes = 0);
    // What leaving does is no part of a spell being cast, or of paying for it (`Cx::still_casting`).
    let casting = cx.g.casting.take();
    leave_having_lost(cx, &[(player, LossReason::Conceded)]);
    cx.g.casting = casting;
}

/// The players of `losses` have lost, each for its reason, and leave the game together; the game ends if one or no player is left
/// (CR 104.2a, 104.4a).
fn leave_having_lost(cx: &mut Cx, losses: &[(PlayerId, LossReason)]) {
    // The board just before the loss, which an ability that triggers on it looks back on (CR 603.10f).
    let before = crate::settle::BeforeLoss::now(cx, losses);
    for &(player, _) in losses {
        cx.st().update_player(player, |pl| pl.lost = true);
    }
    crate::settle::lost_the_game(cx, losses, &before);
    let left: Vec<PlayerId> = cx.s().apnap().collect();
    match left.len() {
        0 => {
            end_game(cx, Outcome::Draw);
            cx.record(Event::GameDrawn { reason: DrawReason::AllLost });
        }
        1 => end_game(cx, Outcome::Won(left[0])),
        _ => {}
    }
    // A player's leaving is a change of its own, no part of what a resolution does before or after it (`StateCheck`): the state
    // triggers judge the game without them now (CR 603.8).
    cx.judge_if_due();
}

/// The game ends with `outcome` (CR 104): every way it ends comes here. At its end every face-down permanent and face-down
/// spell is revealed to all players by its owner (CR 708.9), recorded before the end is, so the history and every seat
/// have it; a seat may look at each from then on (`visibility::knows_face`, the game being over).
pub fn end_game(cx: &mut Cx, outcome: Outcome) {
    if cx.s().is_over() {
        return;
    }
    for (player, card) in face_down_to_reveal(cx, |_| true) {
        cx.record(Event::Revealed { player, card });
    }
    cx.st().set_outcome(outcome);
}

/// Every face-down permanent and face-down spell is revealed to all players by its owner, as a game that is restarted ends (CR
/// 708.9, 728.1): every seat may look at it from then on, though it is about to cease to exist.
pub(crate) fn reveal_face_down(cx: &mut Cx) {
    let revealed = face_down_to_reveal(cx, |_| true);
    reveal_before_ceasing(cx, revealed);
}

/// The face-down permanents (phased out too) and face-down spells (CR 708.9) that `which` takes, each with its owner, who
/// reveals it.
fn face_down_to_reveal(cx: &Cx, which: impl Fn(&Obj) -> bool) -> Vec<(PlayerId, ObjectId)> {
    let s = cx.s();
    [Zone::BATTLEFIELD, Zone::PHASED_OUT, Zone::STACK]
        .into_iter()
        .flat_map(|zone| s.zone(zone).iter().copied())
        .filter(|&id| s.obj(id).face_down && which(s.obj(id)))
        .map(|id| (s.obj(id).owner, id))
        .collect()
}

/// The way `player` loses the game to the next state-based action check (CR 704.5a-c, 704.6c), if they do: 0 or less life,
/// a draw attempted from an empty library since the last check, ten or more poison counters, 21 or more combat damage from
/// one commander, in that order, leaving out each that a static ability says they don't lose for (CR 104.3: Platinum
/// Angel, Phyrexian Unlife). The check itself reads the commander damage once for every player
/// (`loses_to_state_based_actions_given`).
#[cfg(test)]
pub fn loses_to_state_based_actions(cx: &Cx, player: PlayerId) -> Option<LossReason> {
    loses_to_state_based_actions_given(cx, player, &dealt_21_by_a_commander(cx))
}

/// The players dealt 21 or more combat damage by one commander (CR 903.10a), for `loses_to_state_based_actions_given`: none
/// outside a Commander game, where the history is not read for it.
pub fn dealt_21_by_a_commander(cx: &Cx) -> Vec<PlayerId> {
    if cx.s().commander { cx.history().players_dealt_21_by_a_commander(cx.s()) } else { Vec::new() }
}

/// `loses_to_state_based_actions`, with the players `dealt_21_by_a_commander` read once for a whole check.
pub fn loses_to_state_based_actions_given(cx: &Cx, player: PlayerId, commander_beaten: &[PlayerId]) -> Option<LossReason> {
    let p = cx.s().player(player);
    let commander_damage = commander_beaten.contains(&player);
    [
        (p.life <= 0, LossReason::Life),
        (p.drew_from_empty, LossReason::EmptyLibrary),
        (p.poison() >= 10, LossReason::Poison),
        (commander_damage, LossReason::CommanderDamage),
    ]
        .into_iter()
        .find(|&(applies, reason)| applies && !crate::static_rules::doesnt_lose(cx, cx.cards(), player, reason))
        .map(|(_, reason)| reason)
}

/// An effect states that a player wins the game (CR 104.2b): every opponent has lost, which ends the game with them
/// the winner (CR 104.2a). A player who has lost wins nothing. Nor is one who is about to lose to a state-based action
/// (CR 704.5a-c) turned away: the win happens as the effect resolves, and those actions are performed only at the next
/// check, which the end of the game never reaches - the rule that a player who would win and lose simultaneously loses
/// (CR 104.3f) is about a win and a loss that happen at once, not one that is still waiting (Fblthp, Impossibly Lost's
/// ruling). A player who can't win the game (Platinum Angel's "your opponents can't win the game") does not, and nor does
/// one with an opponent who can't lose it: winning is every opponent losing (CR 104.2b, 104.3e).
pub fn win_game(cx: &mut Cx, player: PlayerId) {
    if !can_win(cx, player) {
        return;
    }
    let opponents: Vec<PlayerId> = cx.s().opponents(player).collect();
    for &o in &opponents {
        cx.st().update_player(o, |pl| pl.lost = true);
    }
    // Every opponent has lost before the designations pass, so none of them is passed one on the way (CR 726.4, 727.4).
    crate::designations::monarch_left(cx);
    crate::designations::initiative_left(cx);
    for o in opponents {
        cx.record(Event::GameLost { player: o, reason: LossReason::Effect, had: None });
    }
    end_game(cx, Outcome::Won(player));
}

/// Whether an effect that states that `player` wins the game would have them win it now (`win_game`): they are still in
/// a game that goes on, they can win it, and no opponent of theirs can't lose it (CR 104.2b, 104.3e).
pub(crate) fn can_win(cx: &Cx, player: PlayerId) -> bool {
    !cx.s().player(player).lost
        && !cx.s().is_over()
        && !crate::static_rules::cant_win(cx, cx.cards(), player)
        && !cx.s().opponents(player).any(|o| crate::static_rules::doesnt_lose(cx, cx.cards(), o, LossReason::Effect))
}

/// Records each player whose controller is no longer the one in `before`, which holds each player's (CR 724.1): what a
/// seat sees follows who it controls (CR 724.4), and the history is where who saw which hidden card is asked.
pub(crate) fn record_player_control(cx: &mut Cx, before: &[PlayerId]) {
    for (i, &was) in before.iter().enumerate() {
        let player = PlayerId(i as u8);
        let controller = cx.s().controlled_by(player);
        if controller != was {
            cx.record(Event::PlayerControlled { player, controller });
        }
    }
}

/// The new object `left`, a permanent that has left the game, is in its departure's record (`Event::ZoneChange` to
/// `Zone::GONE`): an object of its own in no zone (CR 400.7), as `left` last was, which no arrival ever made. So nothing
/// that finds the move that made an object by its `new` - the creatures that convoked a spell (CR 702.51c), the spell a
/// prepared card was, the window since a permanent entered - takes the departure for it, however it asks after an object
/// that has left; what asks after the departure asks it by its `old`. `left` itself stays as `cease_together` left it.
fn nowhere(cx: &mut Cx, left: ObjectId) -> ObjectId {
    let old = cx.s().obj(left).clone();
    let mut obj = Obj::new(old.card, old.owner, Zone::GONE);
    obj.controller = old.controller;
    obj.token = old.token;
    obj.card_copy = old.card_copy;
    let new = cx.st().push_obj(obj);
    if let Some(row) = cx.s().last_known(left).copied() {
        let row = cx.st().last_known_push(LastKnown { id: new, ..row });
        cx.st().update_obj(new, |o| o.last_known = Some(row));
    }
    new
}

/// An object in no zone that keeps the permanent `id` as it is now, with the characteristics `chars` (CR 608.2h), in what its
/// controller had as they leave the game (`Had`, CR 800.4i): the permanent itself goes on being its owner's, who stays.
pub(crate) fn as_it_was(cx: &mut Cx, id: ObjectId, chars: &Chars) -> ObjectId {
    let row = departure_known_from(cx, id, chars);
    cx.st().push_as_it_was(id, row)
}

/// Every object `players` own, wherever it is, with its zone: what leaves the game with them (CR 800.4a).
pub(crate) fn owned_by(s: &GameState, players: &[PlayerId]) -> Vec<(Zone, ObjectId)> {
    s.zones.iter().flatten().copied().filter(|&id| players.contains(&s.obj(id).owner)).map(|id| (s.obj(id).zone, id)).collect()
}

/// Players have left a game that goes on without them, at once (CR 800.4a; those losing in one state-based check, CR 704.3):
/// every object they own leaves the game, together, and the effects that gave them control of anything end; then the
/// objects on the stack they control that no card represents cease to exist; then what they still control is exiled. The
/// last player standing wins at once instead (CR 104.2a), and there is nothing left to clear.
///
/// Each phased-in permanent leaving the game with its owner leaves the battlefield (CR 603.6c): recorded as a move from the
/// battlefield to no zone (`Event::ZoneChange` to `Zone::GONE`, its `new` an object in no zone, `nowhere`), so every leaves-the-battlefield ability triggers on it as on any other move from the battlefield, and none
/// that asks where it went - a graveyard ("dies"), exile, a hand - sees it arrive anywhere. They leave together with every
/// attachment they end (CR 701.3d), one event (CR 603.2c), looked back on (CR 603.10a) as the game was just before they
/// left: `before`, where the loss that made them leave was looked back on already (`settle::lost_the_game`), or taken here.
/// A trigger the players who left would control is not put on the stack (CR 800.4d): those are removed below.
pub(crate) fn leave_game(cx: &mut Cx, players: &[PlayerId], before: Option<crate::settle::Before>) {
    if cx.s().apnap().count() < 2 {
        return;
    }
    // Their face-down permanents and spells are revealed to all players as they leave (CR 708.9), each of whom may look at
    // it from then on, though it has ceased to exist (`visibility::knows_face`).
    let revealed = face_down_to_reveal(cx, |o| players.contains(&o.owner));
    reveal_before_ceasing(cx, revealed);
    // The permanents among what they own, phased in (a phased-out one leaves the game but not the battlefield as far as
    // its abilities go, CR 603.6c, 702.26d), the attachments their leaving ends, and the game as it was just before.
    let departing: Vec<ObjectId> = cx.s().battlefield().iter().copied().filter(|&id| players.contains(&cx.s().obj(id).owner)).collect();
    let taken;
    let before = match before {
        Some(before) => Some(before),
        None if !departing.is_empty() => {
            taken = (cx.s().battlefield().to_vec(), crate::settle::Then::now(cx));
            Some(crate::settle::Before { battlefield: &taken.0, then: &taken.1, seen_by_all: &[] })
        }
        None => None,
    };
    let mut events: Vec<Event> = match before {
        Some(before) => attachments_ending(&crate::settle::BoardThen { q: &*cx, then: before.then }, cx.s().battlefield(), |id| departing.contains(&id)).collect(),
        None => Vec::new(),
    };
    // Everything they own, wherever it is, leaves at once: each as it was before any of them left (`cease_together`).
    let owned = owned_by(cx.s(), players);
    for at in (0..cx.s().stack.len()).rev() {
        let item = cx.s().stack[at];
        if item.kind == StackKind::Spell && players.contains(&cx.s().obj(item.object).owner) {
            cx.st().stack_remove(at);
        }
    }
    cease_together_as(cx, &owned, before.and_then(|before| before.then.leaving()));
    // A dungeon among them took their venture marker with it (CR 309.4).
    for &p in players {
        cx.st().update_player(p, |pl| pl.room = 0);
    }
    // The effects that gave them control of objects or of players end (CR 800.4a, 724), and control is settled again (CR
    // 613.1b). One still waiting for a turn ends as it would apply (`turn::take_controlled_turn`), as what else it does
    // (an extra turn for the player it was about) is not the leaver's.
    let gave = |e: &ContinuousEffect| match e.kind {
        EffectKind::Control(p) => players.contains(&p),
        EffectKind::ControlsPlayer(_) => players.contains(&e.controller),
        _ => false,
    };
    if cx.s().effects.iter().any(gave) {
        let controllers: Vec<PlayerId> = (0..cx.s().players.len()).map(|i| cx.s().controlled_by_before_leaving(PlayerId(i as u8), players)).collect();
        let effects_before = cx.s().effects.len();
        cx.st().effects_retain(|e| !gave(e));
        // An effect that ends changes the game with no event (CR 603.8).
        if cx.s().effects.len() < effects_before {
            cx.state_changed();
        }
        record_player_control(cx, &controllers);
    }
    // Control is settled again (CR 613.1b): what the effects ending - those that gave them control, those of the objects
    // that left, and those "for as long as" a condition their leaving ends (an effect "while [its source] remains on the
    // battlefield" or "for as long as you control [it]" whose source left with them, CR 611.2b) - give back. Those changes
    // of control happen as the objects leave and the effects end (CR 800.4a), so they are one event with the departures
    // (CR 603.2c), and an ability that triggers on them looks back (CR 603.10d) on the same game as the departures: just
    // before anything left, a permanent leaving with its owner on it - one of theirs that another player controlled and
    // that triggers on that player losing control of the permanent an Aura leaving with it gave them. The lasting effects'
    // rounds are `settle_lasting_and_control`'s, each change of control recorded and its triggers found below.
    let start = cx.g.log.len();
    let mut own = None;
    let look_back = before.is_none();
    lasting_and_control_rounds(cx, |cx| {
        let (moved, taken) = settle_control_recorded(cx, look_back && own.is_none());
        own = own.take().or(taken);
        moved
    });
    let own = own.as_ref().map(|(battlefield, then)| crate::settle::Before { battlefield, then, seen_by_all: &[] });
    let before = before.or(own);
    let mut batch: Vec<Event> =
        cx.g.log[start..].iter().map(|r| r.event).filter(|e| matches!(e, Event::ControlChanged { .. })).collect();
    // What left the battlefield left combat (CR 506.4).
    let gone = |id: ObjectId| cx.s().obj(id).zone.is(ZoneKind::Gone);
    let in_combat = cx.s().attackers.iter().flat_map(|a| [a.id].into_iter().chain(a.target.object()));
    let departed: Vec<ObjectId> = in_combat.chain(cx.s().blockers.iter().copied()).filter(|&id| gone(id)).collect();
    remove_from_combat(cx, &departed);
    // Their permanents have left the battlefield (CR 603.6c), and what triggers on that is found, as for any move from it.
    for &id in &departing {
        let new = nowhere(cx, id);
        events.push(Event::ZoneChange { old: id, new, from: Zone::BATTLEFIELD, to: Zone::GONE, reason: ZoneReason::Other, part: false,
            put_by: None, enchanted_left: None, from_revealed_hand: false, to_revealed_hand: false, shuffled_in: false, arranged: false, arranged_first: false, sent_by: ObjectId::NONE });
    }
    if !events.is_empty() {
        cx.record_batch(&events);
        crate::library_visibility::sync(cx);
        batch.extend(events);
        crate::settle::collect_batch(cx, &batch, before, start);
    } else if !batch.is_empty() {
        collect_control_changes(cx, &batch, before, start);
    }
    // Then the objects on the stack they control that no card represents (an ability, a copy of a spell) cease to exist,
    // and a spell they control that another owns is exiled with their other objects below.
    let mut exiled: Vec<ObjectId> = Vec::new();
    for at in (0..cx.s().stack.len()).rev() {
        let item = cx.s().stack[at];
        if !players.contains(&item.controller) {
            continue;
        }
        cx.st().stack_remove(at);
        if item.kind != StackKind::Spell {
            continue;
        }
        if cx.s().obj(item.object).card_copy {
            cease_to_exist(cx, Zone::STACK, item.object);
        }
    }
    // Those spells are what they still control in the stack's zone, a spell they are in the middle of casting among them, which
    // is there from the start (CR 601.2a) and has a stack item only once its modes and the like are announced.
    exiled.extend(cx.s().zone(Zone::STACK).iter().rev().filter(|&&id| players.contains(&cx.s().obj(id).controller)));
    // Triggers they control that have not yet been put on the stack have nothing to go on it (CR 800.4d).
    for at in (0..cx.s().triggers.len()).rev() {
        if players.contains(&cx.s().triggers[at].controller) {
            cx.st().trigger_remove(at);
        }
    }
    for at in (0..cx.s().delayed.len()).rev() {
        if players.contains(&cx.s().delayed[at].controller) {
            cx.st().delayed_remove(at);
        }
    }
    // What they still control is exiled (CR 800.4a), a phased-out permanent included (CR 702.26n) once the effects that
    // gave them control of it have ended; one that goes back to another player phases in later (`phasing::untap_step`). So is
    // what an effect that ended as they left would give back to a player who has left, them or another (CR 800.4c).
    let phased: Vec<ObjectId> = cx.s().zone(Zone::PHASED_OUT).iter().copied().filter(|&id| players.contains(&cx.s().obj(id).controller)).collect();
    for &id in &phased {
        settle_controller(cx, id);
    }
    exiled.extend(left_without_a_player(cx));
    let moves: Vec<Moving> = exiled.into_iter().map(|id| Moving::to(id, Zone::exile(cx.s().obj(id).owner))).collect();
    if !moves.is_empty() {
        move_together(cx, &moves, ZoneReason::Exile);
    }
    // Their permanents that left with them leave what they exiled or phased out "until" they left to come back
    // (CR 610.3, 610.4).
    takeback::returns(cx);
    // What controls a player searching their library may have left with them, or come to another player (CR 724.2).
    if !cx.g.takeback.searching.is_empty() {
        crate::searching::renew_control(cx);
    }
}

#[cfg(test)]
#[path = "one_arrival_tests.rs"]
mod one_arrival_tests;

#[cfg(test)]
#[path = "departed_damage_tests.rs"]
mod departed_damage_tests;

#[cfg(test)]
#[path = "recipient_replacement_tests.rs"]
mod recipient_replacement_tests;

#[cfg(test)]
#[path = "shield_total_tests.rs"]
mod shield_total_tests;
#[cfg(test)]
#[path = "asking_order_tests.rs"]
mod asking_order_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Setup};

    fn creature(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
        c.is(CardType::Creature)
    }

    fn two_counters(_: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
        entering.counters[CounterKind::PlusOne as usize] += 2;
        Ok(())
    }

    /// "The next time target creature adapts this turn, it adapts as though it had no +1/+1 counters on it" (CR 611.2a, 701.46a):
    /// the creature's next time uses up every such effect on it, and no other creature's does.
    #[test]
    fn the_next_time_it_adapts_uses_up_what_was_about_it() {
        let mut game = crate::given_words_tests::game_with(&[]);
        let [this, other] = [0; 2].map(|_| crate::given_words_tests::put(&mut game, &crate::given_words_tests::BEAR));
        let mut cx = crate::given_words_tests::cx(&mut game);
        for _ in 0..2 {
            cantrip_api::Game::add_effect(&mut cx, this, this, EffectKind::AdaptsAsThoughNoCounters, Duration::EndOfTurn);
        }
        assert!(!begin_to_adapt(&mut cx, other));
        assert!(begin_to_adapt(&mut cx, this));
        assert!(!begin_to_adapt(&mut cx, this), "both were about the same next time");
    }

    /// Humility's first half: "All creatures lose all abilities."
    static HUMBLER: CardDef = CardDef {
        name: "Humbler",
        types: TypeSet::of(&[CardType::Enchantment]),
        statics: &[loses_all_abilities(creature, "")],
        ..CardDef::BLANK
    };
    /// "This creature enters with two +1/+1 counters on it."
    static GROWN: CardDef = CardDef {
        name: "Grown",
        types: TypeSet::of(&[CardType::Creature]),
        power: Some(0),
        toughness: Some(0),
        enters: Some(two_counters),
        ..CardDef::BLANK
    };
    /// The same of an artifact, which "all creatures" does not reach.
    static GROWN_RELIC: CardDef = CardDef { name: "Grown Relic", types: TypeSet::of(&[CardType::Artifact]), enters: Some(two_counters), ..CardDef::BLANK };

    fn artifact(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
        c.is(CardType::Artifact) && !c.is(CardType::Creature)
    }

    fn add_creature(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
        c.types = c.types.with(CardType::Creature);
    }

    /// March of the Machines' first half: "Each noncreature artifact is an artifact creature."
    static ANIMATOR: CardDef = CardDef {
        name: "Animator",
        types: TypeSet::of(&[CardType::Enchantment]),
        statics: &[static_ability(Layer::Type, artifact, add_creature, "")],
        ..CardDef::BLANK
    };

    fn entering(id: ObjectId) -> Entering {
        Entering::new(id, PlayerId(0))
    }

    /// A game with Bot1's hand holding `on_battlefield`'s cards, put onto the battlefield in that order, and then Grown and
    /// Grown Relic, left in the hand (returned).
    fn game_with(on_battlefield: &[&'static CardDef]) -> (Game, Vec<ObjectId>) {
        let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&HUMBLER, &ANIMATOR, &GROWN, &GROWN_RELIC, &BAN])));
        let mut deck: Vec<CardId> = on_battlefield.iter().map(|&d| cards.id_of(d)).collect();
        deck.extend([cards.id_of(&GROWN), cards.id_of(&GROWN_RELIC)]);
        let mut game = Game::new(cards, &Setup { decks: vec![deck, Vec::new()], ..Setup::default() });
        let hand = Zone::hand(PlayerId(0));
        let held: Vec<ObjectId> = game.state.zone(hand).to_vec();
        for &id in &held[..on_battlefield.len()] {
            let timestamp = game.state.timestamp();
            game.state.zone_remove(hand, id);
            game.state.update_obj(id, |o| {
                o.zone = Zone::BATTLEFIELD;
                o.timestamp = timestamp;
            });
            game.state.zone_push(Zone::BATTLEFIELD, id);
            game.state.see_statics();
        }
        (game, held[on_battlefield.len()..].to_vec())
    }

    /// The counters each of Grown and Grown Relic would enter with, `on_battlefield` there first; each card is still in the
    /// hand afterwards.
    fn entering_counters(on_battlefield: &[&'static CardDef]) -> Vec<(&'static str, i32)> {
        let (mut game, held) = game_with(on_battlefield);
        let hand = Zone::hand(PlayerId(0));
        let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let mut out = Vec::new();
        for &id in &held {
            let mut entering = entering(id);
            assert!(prepare_entry(&mut cx, &mut entering).is_ok());
            // Its own replacements left to apply (`Entering::own`), applied as they would be with nothing else to order.
            apply_own_entering(&mut cx, &mut entering, PlayerId(0), false, false);
            assert!(cx.s().obj(id).zone == hand && cx.s().zone(hand).contains(&id) && !cx.s().battlefield().contains(&id));
            out.push((cx.cards().get(cx.s().obj(id).card).name, entering.counters[CounterKind::PlusOne as usize]));
        }
        out
    }

    /// CR 614.12: a creature entering while "all creatures lose all abilities" applies has, as it would exist on the
    /// battlefield, no "enters with" ability, so it gets no counters; an artifact the ability does not reach gets its two, and
    /// so does the creature with nothing on the battlefield. The question leaves both cards where they were.
    #[test]
    fn an_entering_permanent_that_would_lose_its_abilities_has_no_enters_replacement() {
        assert_eq!(entering_counters(&[]), [("Grown", 2), ("Grown Relic", 2)]);
        assert_eq!(entering_counters(&[&HUMBLER]), [("Grown", 0), ("Grown Relic", 2)]);
    }

    /// CR 614.12: "continuous effects that already exist and would apply to the permanent" are those of every layer, other
    /// objects' type-changing ones included: an artifact that "each noncreature artifact is an artifact creature" would make a
    /// creature there loses its "enters with" to "all creatures lose all abilities" (Everflowing Chalice under March of the
    /// Machines and Humility), whichever of the two came first; the creature card does as before.
    #[test]
    fn an_entering_artifact_another_effect_would_make_a_creature_is_judged_as_one() {
        assert_eq!(entering_counters(&[&ANIMATOR]), [("Grown", 2), ("Grown Relic", 2)]);
        assert_eq!(entering_counters(&[&ANIMATOR, &HUMBLER]), [("Grown", 0), ("Grown Relic", 0)]);
        assert_eq!(entering_counters(&[&HUMBLER, &ANIMATOR]), [("Grown", 0), ("Grown Relic", 0)]);
    }

    /// `as_it_would_exist` reads the entering object through every layer as it would be on the battlefield, and leaves it,
    /// its zone and the battlefield as they were; with the answer on `Cx::entering`, `Query::chars` and
    /// `Query::lost_all_abilities` answer so of that object and of no other.
    #[test]
    fn the_object_about_to_enter_is_answered_as_it_would_exist_and_left_where_it_is() {
        let (mut game, held) = game_with(&[&ANIMATOR, &HUMBLER]);
        let relic = held[1];
        let row = game.state.obj(relic).clone();
        let battlefield = game.state.battlefield().to_vec();
        let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let would = as_it_would_exist(&mut cx, &entering(relic));
        assert!(would.chars.is(CardType::Creature) && would.chars.is(CardType::Artifact) && would.lost);
        assert!(*cx.s().obj(relic) == row && cx.s().battlefield() == battlefield.as_slice());
        assert!(!cx.chars(relic).is(CardType::Creature) && !cx.lost_all_abilities(relic));
        cx.entering = Some(would);
        assert!(cx.chars(relic).is(CardType::Creature) && cx.lost_all_abilities(relic));
        assert!(!cx.chars(held[0]).is(CardType::Artifact));
    }

    /// CR 608.2h, 400.7: a permanent's name is part of its last-known information. Animator, named Everflame by an effect
    /// (CR 612.8, The Irencrag's), is Everflame as it last was once it has gone to the graveyard, where the card it now is
    /// has its own name.
    #[test]
    fn a_name_an_effect_set_is_the_last_known_name_of_a_permanent_that_left() {
        let (mut game, _) = game_with(&[&ANIMATOR]);
        let animator = game.state.battlefield()[0];
        let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_effect(&mut cx, animator, animator, EffectKind::SetName("Everflame"), Duration::Indefinite);
        assert_eq!(cx.chars(animator).name, "Everflame");
        let card = move_to(&mut cx, animator, Zone::graveyard(PlayerId(0)));
        assert_eq!(cx.chars(animator).name, "Everflame");
        assert!(cx.chars(animator).name_set());
        assert_eq!(cx.chars(card).name, "Animator");
    }

    /// Melira's "creatures you control can't have -1/-1 counters put on them" (CR 122.6, 101.2).
    fn no_minus_counters_on_your_creatures(q: &dyn Query, asker: &Asker, object: ObjectId, controller: PlayerId, kind: CounterKind) -> bool {
        kind == CounterKind::MinusOne && controller == asker.controller && q.chars(object).is(CardType::Creature)
    }

    static BAN: CardDef = CardDef {
        name: "Minus Ban",
        types: TypeSet::of(&[CardType::Creature]),
        power: Some(2),
        toughness: Some(2),
        counter_bans: &[no_minus_counters_on_your_creatures],
        ..CardDef::BLANK
    };

    /// The -1/-1 counters each of Grown and Grown Relic has, put onto the battlefield from the hand "with a -1/-1 counter on
    /// it" (persist's words, CR 702.79a), `on_battlefield` there first.
    fn minus_counters(on_battlefield: &[&'static CardDef]) -> Vec<(&'static str, i32)> {
        let (mut game, held) = game_with(on_battlefield);
        let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let mut out = Vec::new();
        for &id in &held {
            let new = put_onto_battlefield_with(&mut cx, &[(id, PlayerId(0), false)], ZoneReason::Other, &[(CounterKind::MinusOne, 1)]).expect("nothing is asked")[0];
            out.push((cx.cards().get(cx.s().obj(new).card).name, cx.s().obj(new).counters(CounterKind::MinusOne)));
        }
        out
    }

    /// CR 614.12, 122.6: a counter ban is asked of the permanent as it would exist on the battlefield. Under the Ban, the
    /// creature card gets no -1/-1 counter and the artifact card does; with the Animator making every noncreature artifact a
    /// creature there, neither does - the artifact is judged as the creature it enters as, not the card it was.
    #[test]
    fn a_counter_ban_judges_an_entering_permanent_as_it_would_exist() {
        assert_eq!(minus_counters(&[]), [("Grown", 1), ("Grown Relic", 1)]);
        assert_eq!(minus_counters(&[&BAN]), [("Grown", 0), ("Grown Relic", 1)]);
        assert_eq!(minus_counters(&[&BAN, &ANIMATOR]), [("Grown", 0), ("Grown Relic", 0)]);
    }

    /// CR 701.24c: both a stale specific reference and a move replacement still shuffle the referenced owner's library.
    #[test]
    fn shuffled_in_shuffles_the_referenced_library_when_the_object_does_not_arrive() {
        fn game_with_library() -> (Game, ObjectId) {
            let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&GROWN])));
            let deck = vec![cards.id_of(&GROWN); 12];
            let game = Game::new(cards, &Setup { decks: vec![deck, Vec::new()], ..Setup::default() });
            let source = game.state.zone(Zone::hand(PlayerId(0)))[0];
            (game, source)
        }

        // The object left its zone before the effect resolves: its old reference no longer moves anything, but the
        // owner's library is still shuffled.
        let (mut game, source) = game_with_library();
        let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        put_into_graveyard(&mut cx, &[source]);
        let rng = cx.s().rng;
        put_into_library(&mut cx, &[source], LibraryPlace::ShuffledIn);
        assert!(cx.s().obj(source).became.is_some());
        assert_eq!(cx.s().zone(Zone::graveyard(PlayerId(0))).len(), 1);
        assert_ne!(cx.s().rng, rng);

        // A battlefield object would move, but a replacement sends it elsewhere. Its owner's library is still shuffled.
        let (mut game, source) = game_with_library();
        let hand = Zone::hand(PlayerId(0));
        let timestamp = game.state.timestamp();
        game.state.zone_remove(hand, source);
        game.state.update_obj(source, |o| {
            o.zone = Zone::BATTLEFIELD;
            o.timestamp = timestamp;
            o.exile_on_leave = true;
        });
        game.state.zone_push(Zone::BATTLEFIELD, source);
        game.state.see_statics();
        let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let rng = cx.s().rng;
        let moved = put_into_library(&mut cx, &[source], LibraryPlace::ShuffledIn);
        assert!(moved.is_empty(), "exiled instead, it was never put into the library (CR 614.6)");
        assert_eq!(cx.s().zone(Zone::exile(PlayerId(0))), [cx.s().obj(source).became.unwrap()]);
        assert_ne!(cx.s().rng, rng);

        // Phasing leaves the same object, but does not make the library shuffle impossible.
        let (mut game, source) = game_with_library();
        let hand = Zone::hand(PlayerId(0));
        game.state.zone_remove(hand, source);
        game.state.update_obj(source, |o| o.zone = Zone::PHASED_OUT);
        game.state.zone_push(Zone::PHASED_OUT, source);
        let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let rng = cx.s().rng;
        put_into_library(&mut cx, &[source], LibraryPlace::ShuffledIn);
        assert_eq!(cx.s().obj(source).zone, Zone::PHASED_OUT);
        assert_ne!(cx.s().rng, rng);
    }

    /// CR 701.26a, 400.7, 702.26b: only an untapped permanent present on the battlefield can become tapped. Repeating
    /// the instruction, remembering an old object, naming a card in hand, or a phased-out permanent does nothing and
    /// announces no tapped event.
    #[test]
    fn tap_only_changes_a_live_untapped_permanent_on_the_battlefield() {
        let (mut game, held) = game_with(&[&ANIMATOR]);
        let permanent = game.state.battlefield()[0];
        let mut cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: Some(PlayerId(0)), producing: None, reached: None };
        cantrip_api::Game::tap(&mut cx, permanent);
        assert!(cx.s().obj(permanent).tapped);
        assert_eq!(cx.g.log.iter().filter(|r| matches!(r.event, Event::Tapped { permanent: id, .. } if id == permanent)).count(), 1);
        let mark = cx.s().mark();
        let events = cx.g.log.len();
        cantrip_api::Game::tap(&mut cx, permanent);
        cantrip_api::Game::tap(&mut cx, held[0]);
        assert_eq!(cx.s().mark(), mark);
        assert_eq!(cx.g.log.len(), events);
        assert!(!cx.s().obj(held[0]).tapped);

        cantrip_api::Game::untap(&mut cx, permanent);
        let returned = return_to_hand(&mut cx, &[permanent])[0];
        let mark = cx.s().mark();
        let events = cx.g.log.len();
        cantrip_api::Game::tap(&mut cx, permanent);
        cantrip_api::Game::tap(&mut cx, returned);
        assert_eq!(cx.s().mark(), mark);
        assert_eq!(cx.g.log.len(), events);
        assert!(!cx.s().obj(permanent).tapped && !cx.s().obj(returned).tapped);

        let phased = put_onto_battlefield(&mut cx, &[(returned, PlayerId(0), false)], ZoneReason::Other).expect("no choices")[0];
        crate::phasing::phase_out(&mut cx, &[phased], None, false);
        let mark = cx.s().mark();
        let events = cx.g.log.len();
        cantrip_api::Game::tap(&mut cx, phased);
        assert_eq!(cx.s().mark(), mark);
        assert_eq!(cx.g.log.len(), events);
        assert!(!cx.s().obj(phased).tapped);
    }
}
