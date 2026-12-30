//! Replacement effects (CR 614, 616): finding the ones that apply to a proposed event, having the affected player
//! order them when there are several, and applying them one at a time until none is left.
//!
//! The effects belong to cards (`CardDef::replacements`): the core knows no card. An event that nothing on the board
//! could replace costs one scan of the battlefield for a flag per card, and nothing is built. One keyword's replacement
//! is the core's own and is ordered with the cards' like any other: madness (CR 702.35a), of a card being discarded.
//!
//! Prevention effects (CR 615) are ordered with them (CR 616.1): a static ability's (`CardDef::preventions`), one a
//! resolved spell or ability made (`EffectKind::Prevention`), protection's (CR 702.16e) and the damaged creature's absorb
//! (CR 702.64a). Each that prevents damage records it (`Event::DamagePrevented`, CR 615.6), and none prevents damage that can't be prevented or is reduced by it
//! (CR 615.12): one applies to such damage only where it has more to do that doesn't depend on the prevention.

use cantrip_api::*;

use crate::layers::{live, GivenReplacement};
use crate::cast::as_cast::WithWords;
use crate::Cx;

/// Where a replacement effect is defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Origin {
    /// One of its source card's `replacements`.
    Printed,
    /// One its source was given as an ability (CR 613.1f, `AbilityDef::Replacement`), by which of its abilities it is (CR
    /// 113.2c): two instances of one keyword are two effects (CR 616.1), and each stays itself whatever others come and go.
    Given(AbilityInstance),
    /// One a spell or ability made (CR 611.2, `EffectKind::Replacement`), named by that effect's timestamp: one of the
    /// `granted_replacements` of the card the effect names.
    Granted(u32),
    /// Madness's static ability (CR 702.35a), the core's own keyword replacement, of the discarded card: the index is its place
    /// among those the card has (`static_rules::madness`), its own first.
    Madness,
    /// Commander owner's replacement of a move into hand or library (CR 903.9b).
    Commander,
    /// A spell's own "exile this card instead of putting it anywhere else any time it would leave the stack": flashback's,
    /// harmonize's or aftermath's (CR 702.34a, 702.180a, 702.127a; `ZoneChange::flashback`), of the spell leaving.
    Flashback,
    /// "If that spell would be put into your graveyard, exile it instead" (CR 614.1a; `ZoneChange::exile_instead`): the
    /// replacement the effect that had the spell cast made, of the spell leaving the stack for its graveyard.
    ExileInstead,
    /// A counterspell's "if that spell is countered this way, put it [there] instead of into that player's graveyard" (CR
    /// 701.6a, 614.1a; `ZoneChange::countered_to`): of the countered spell leaving the stack for its graveyard. A self-replacement
    /// effect (CR 614.15), so it applies before every other (CR 616.1a).
    CounteredTo,
    /// An Adventure spell's exile as it resolves (CR 716.3d; `ZoneChange::adventure`).
    Adventure,
    /// An Omen spell's shuffle into its owner's library as it resolves (CR 721.3d; `ZoneChange::omen`).
    Omen,
    /// Rebound's exile as the spell resolves (CR 702.88a; `ZoneChange::rebound`).
    Rebound,
    /// "If it would leave the battlefield, exile it instead of putting it anywhere else": unearth's (CR 702.84a) and the
    /// effects worded as it is (From the Catacombs), of a permanent marked so (`Obj::exile_on_leave`), and the ability an effect
    /// gave one (`AbilityDef::ExileOnLeave`).
    Unearth,
    /// Finality counters' "if this permanent would be put into a graveyard from the battlefield, exile it instead" (CR 122.1h).
    Finality,
    /// The Astrotorium card back's "if [it] would be put into a zone other than the battlefield, exile, or the command zone from
    /// anywhere, instead its owner puts it into the command zone" (CR 718.6): the junkyard (CR 718.6a). It "may apply more than
    /// once to the same event", an exception to CR 614.5.
    Astrotorium,
    /// A regeneration shield (CR 701.19a, 614.8): of a permanent that would be destroyed (`ZoneChange::destroy`).
    Regeneration,
    /// Shield counters' replacement of a destruction and prevention of damage (CR 122.1c): of the permanent they are on.
    ShieldCounter,
    /// Protection's prevention of damage (CR 702.16e, 702.16j), a prevention effect ordered with the replacement effects that
    /// would change the same damage (CR 616.1): of the protected permanent, or the source of a player's protection. Each quality
    /// is an ability of its own (CR 702.16h).
    Protection(ProtectionQuality),
    /// One of its source card's `preventions`, a static ability's prevention effect (CR 615, 604).
    Prevention,
    /// A prevention effect its source was given as an ability (CR 613.1f, `AbilityDef::Prevention`), named as `Given` is.
    GivenPrevention(AbilityInstance),
    /// Absorb (CR 702.64a, `AbilityDef::Absorb`), of the creature the damage would be dealt to: the instance numbered by the
    /// candidate's index among those it has (`absorbs`), each a prevention effect of its own (CR 702.64c).
    Absorb,
    /// A prevention effect a spell or ability made (CR 611.2, 615, `EffectKind::Prevention`), named by that effect's
    /// timestamp: one of its source card's `granted_preventions`.
    GrantedPrevention(u32),
    /// "Each land played this way enters tapped" (CR 305.1, 614.1d, `PlayGrant::enters_tapped`): the replacement the effect
    /// that gave a permission to play the land made, of the land played by it.
    PlayedTapped,
    /// The entering permanent's own "enters tapped", "enters with" or "as it enters" (CR 614.1c-d, 614.12): this card's
    /// `CardDef::enters`, the one in `Entering::own` at the candidate's index. Ordered with the others that modify how it
    /// enters (CR 616.1): a land's own "enters tapped" and Spelunking's "lands you control enter untapped" in either order.
    Enters(CardId),
    /// An instance of riot the entering permanent would have (CR 702.136a-b, `ops::apply_riot`): each is applied separately,
    /// offered while it would have more instances than have applied, and ordered with the others that modify how it enters
    /// (CR 616.1).
    Riot,
    /// An "enters with ... counters" ability the entering permanent would have, printed or given (CR 614.1c, `AbilityDef::EntersWith`:
    /// bloodthirst, CR 702.54a), the candidate's index telling its instances apart (CR 702.54c): offered while it would have it
    /// and get counters by it, and ordered with the others that modify how it enters (CR 616.1).
    EntersWith(AbilityRef),
    /// "It enters with ... counters on it if it's a ..." of the effect putting the entering permanent onto the battlefield
    /// (CR 614.1c, `Entering::counters_if`): of the permanent itself, offered while it would be one of what it names, and
    /// ordered with the others that modify how it enters (CR 616.1).
    CountersIf,
    /// "This permanent enters with a number of loyalty counters on it equal to its printed loyalty number" (CR 306.5b), a battle's
    /// defense counters (CR 310.4b) and a Saga's lore counters (CR 715.3a-b): the intrinsic ability of the entering permanent,
    /// offered while it would be one of those and have it (`ops::intrinsic_counters`), and ordered with the others that modify how
    /// it enters (CR 616.1) where that can make a difference (`intrinsic_order_matters`).
    Intrinsic,
    /// Stun counters' "if a permanent with a stun counter on it would become untapped, instead remove a stun counter from it"
    /// (CR 122.1d): one effect however many it has, of the permanent they are on.
    Stun,
}

/// One effect that applies to the event: its source, and which of the source's replacements it is.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Candidate {
    source: ObjectId,
    index: u8,
    origin: Origin,
}

/// An effect already applied to the event (CR 614.5): its source, its index and where it is defined.
pub(crate) type Applied = (ObjectId, u8, Origin);

/// What madness's replacement says it does, for the player who orders it with others (CR 616.1).
const MADNESS_HINT: &str = "madness discards it into exile, then it may be cast for its madness cost";

/// What a spell's flashback (or harmonize, or aftermath) says it does, for the player who orders it with others (CR 616.1).
const FLASHBACK_HINT: &str = "exile it instead of putting it anywhere else, as it was cast with flashback";

/// What the "exile it instead" of the effect a spell was cast by says it does, for the player who orders it (CR 616.1).
const EXILE_INSTEAD_HINT: &str = "exile it instead of putting it into the graveyard, as the effect it was cast by says";

/// What the dream-counter exile of a spell says it does (Goliath Daydreamer's trigger; CR 616.1).
const DREAM_EXILE_HINT: &str = "exile it with a dream counter on it instead of putting it into the graveyard";

/// What the plotting exile of a spell says it does (Lilah, Undefeated Slickshot's trigger; CR 616.1).
const PLOT_EXILE_HINT: &str = "exile it instead of putting it into the graveyard, and it becomes plotted";

/// What the bottom-of-library rider of a spell says it does (Kylox's Voltstrider's cast; CR 616.1).
const BOTTOM_OF_LIBRARY_HINT: &str = "put it on the bottom of its owner's library instead of the graveyard";

/// What a counterspell's "put it [there] instead of into that player's graveyard" says it does (Remand, Memory Lapse,
/// Desertion), by where it puts the spell.
fn countered_to_hint(to: Option<CounteredTo>) -> &'static str {
    match to {
        Some(CounteredTo::Zone(CounterTo::Hand)) => "put it into its owner's hand instead of the graveyard, as the spell countering it says",
        Some(CounteredTo::Zone(CounterTo::LibraryTop)) => "put it on top of its owner's library instead of the graveyard, as the spell countering it says",
        Some(CounteredTo::Zone(CounterTo::LibraryBottom)) => "put it on the bottom of its owner's library instead of the graveyard, as the spell countering it says",
        Some(CounteredTo::Battlefield(_)) => "put it onto the battlefield instead of into the graveyard, as the spell countering it says",
        Some(CounteredTo::Zone(CounterTo::Exile)) | None => "exile it instead of putting it into the graveyard, as the spell countering it says",
    }
}

/// What the rules' replacements of a spell resolving, a permanent leaving and a destruction say they do, for the player who
/// orders them with others (CR 616.1).
const ADVENTURE_HINT: &str = "exile it on an Adventure, to be cast later as itself";
const OMEN_HINT: &str = "shuffle it into its owner's library, as an Omen";
const REBOUND_HINT: &str = "exile it with rebound, to be cast again at the next upkeep";
const UNEARTH_HINT: &str = "exile it instead of putting it anywhere else";
const FINALITY_HINT: &str = "exile it, as it has a finality counter";
const ASTROTORIUM_HINT: &str = "put it into the junkyard instead, as it has an Astrotorium card back";
const REGENERATION_HINT: &str = "regenerate it instead of destroying it";
const SHIELD_DESTROY_HINT: &str = "remove a shield counter from it instead of destroying it";
const SHIELD_DAMAGE_HINT: &str = "prevent the damage and remove a shield counter from it";
const STUN_HINT: &str = "remove a stun counter from it instead of untapping it";

/// What protection's prevention says it does, for the player who orders it with others (CR 616.1).
const PROTECTION_HINT: &str = "protection prevents the damage";

/// The same of protection from a color, by `Color`.
const COLOR_PROTECTION_HINTS: [&str; 5] = [
    "protection from white prevents the damage",
    "protection from blue prevents the damage",
    "protection from black prevents the damage",
    "protection from red prevents the damage",
    "protection from green prevents the damage",
];

/// What a permission's "enters tapped" says it does, for the player who orders it with others (CR 616.1).
const PLAYED_TAPPED_HINT: &str = "a land played this way enters tapped";

/// What a permanent's own entering replacement says it does where its text has no line for it (CR 616.1).
const ENTERS_HINT: &str = "its own replacement as it enters";

/// What an instance of riot says it does, for the player who orders it with others (CR 616.1, 702.136a).
const RIOT_HINT: &str = "riot: it enters with an additional +1/+1 counter, or gains haste";

/// What the "it enters with ... counters on it if it's a ..." of the effect putting it onto the battlefield says it does
/// (CR 616.1, `Entering::counters_if`).
const COUNTERS_IF_HINT: &str = "it enters with the additional counters the effect putting it onto the battlefield gives it";

/// What the intrinsic ability of a planeswalker, a battle or a Saga (`Origin::Intrinsic`) says it does, for the player who orders
/// it with others (CR 616.1, 306.5b, 310.4b, 715.3a).
fn intrinsic_hint(def: &CardDef) -> &'static str {
    if def.loyalty.is_some() {
        "it enters with its loyalty counters"
    } else if def.defense.is_some() {
        "it enters with its defense counters"
    } else {
        "it enters with its lore counters"
    }
}

/// What a permanent's own entering replacement (`CardDef::enters`, `CardDef::enters_as_copy`), or a static ability that has others
/// enter as a copy (`CardDef::enter_as_copy_rules`), says it does, for the player who orders it with others
/// (CR 616.1): the line of its card's rules text that says how it enters ("This land enters tapped.", "As this creature
/// enters, choose a color.") - not reminder text ("(As this Saga enters ...)"), nor a triggered ability's line ("When this
/// creature enters, ...", "Landfall — Whenever a land you control enters, ...").
pub(crate) fn enters_hint(def: &CardDef) -> &'static str {
    let text: &'static str = def.text;
    text.lines().map(str::trim).find(|line| says_how_it_enters(line)).unwrap_or(ENTERS_HINT)
}

/// Whether a line of rules text is a static ability's that speaks of entering: "enter" outside its reminder text, and no
/// trigger word starting the ability, after an ability word if it has one (CR 207.2c).
pub(crate) fn says_how_it_enters(line: &str) -> bool {
    let mut words = String::with_capacity(line.len());
    let mut depth = 0u32;
    for c in line.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => words.push(c),
            _ => {}
        }
    }
    let words = words.trim();
    let ability = match words.split_once(" — ") {
        Some((word, rest)) if !word.contains(['.', ',', ':']) => rest,
        _ => words,
    };
    words.contains("enter") && !["When ", "Whenever ", "At "].iter().any(|t| ability.starts_with(t))
}

/// Whether some replacement effect could apply to `change`, other than an entering permanent's own (`Entering::own`): the
/// guard that keeps an entry with nothing to order free of the ordering.
pub(crate) fn zone_change_possible(cx: &Cx, change: &ZoneChange) -> bool {
    possible(cx, Some(change.object)) || change.to.is(ZoneKind::Battlefield) && graveyards_replace_entries(cx) || madness_applies(cx, change) || played_tapped_applies(cx, change) || flashback_applies(change) || change.exile_instead.iter().any(|e| exile_instead_applies(cx, change, e))
        || countered_to_applies(change)
        || resolving_applies(change)
        || leaving_applies(cx, change)
        || astrotorium_applies(cx, change)
}

/// `change` sent to `instead` by the entering permanent's own replacement (`Entering::instead`, CR 614.12): no entry any more,
/// but a move there of the object as it is, under its controller (Mox Diamond's "put it into its owner's graveyard").
pub(crate) fn sent_instead(cx: &Cx, mut change: ZoneChange, instead: Zone) -> ZoneChange {
    change.to = instead;
    change.put_by = None;
    change.tapped = false;
    change.subtypes = SubtypeSet::NONE;
    change.becomes = AlsoBecomes::NONE;
    change.controller = cx.s().obj(change.object).controller;
    change.counters_by = change.controller;
    change
}

/// The replacement effects that modify how a permanent enters (CR 614.12) applied to its entry: its own still to apply
/// (`Entering::own`), which change `entering`, among the others, in the order its controller chooses (CR 616.1). Called by
/// `ops::entry_replacements` with the permanent judged as it would exist (`Cx::entering`).
pub(crate) fn entry(cx: &mut Cx, change: ZoneChange, entering: &mut Entering) -> ZoneChange {
    let mut proposal = Proposal::ZoneChange(change);
    apply_to(cx, &mut proposal, Some(entering));
    match proposal {
        Proposal::ZoneChange(change) => change,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// "Each land played this way enters tapped" (CR 305.1, 614.1d): a land played by a permission that says so, entering
/// untapped as the proposal stands. Judged before the land moves, while it is still where it was played from and the
/// permission is there to read: the land play keeps only the permission it was made by (`actions::act`).
fn played_tapped_applies(cx: &Cx, z: &ZoneChange) -> bool {
    z.reason == ZoneReason::PlayLand
        && z.to.is(ZoneKind::Battlefield)
        && !z.tapped
        && cx.s().permissions.iter().any(|p| p.what == Playable::Card(z.object) && p.grant.enters_tapped)
}

/// Madness (CR 702.35a): "If a player would discard this card, that player discards it, but exiles it instead of putting
/// it into their graveyard." A static ability of the card, its own or one a permanent gives it (`static_rules::madness`),
/// functioning while it is in a hand; once another effect has sent the card elsewhere than the graveyard it no longer applies (CR 616.1f).
fn madness_applies(cx: &Cx, z: &ZoneChange) -> bool {
    z.reason == ZoneReason::Discard
        && z.from.is(ZoneKind::Hand)
        && z.to.is(ZoneKind::Graveyard)
        && !crate::static_rules::madness(cx, cx.cards(), z.object).is_empty()
}

/// The `index`th madness ability of the discarded `card` (`Origin::Madness`).
fn madness_of(cx: &Cx, card: ObjectId, index: u8) -> Option<Madness> {
    crate::static_rules::madness(cx, cx.cards(), card).get(index as usize).copied()
}

/// Flashback's, harmonize's or aftermath's replacement (CR 702.34a, 702.180a, 702.127a): "exile this card instead of putting it
/// anywhere else any time it would leave the stack" - so of a card (a copy of a spell, or of a card, is no card, CR 707.10)
/// that would leave the stack for any zone but exile. Once another effect has exiled it, it no longer applies (CR 616.1f).
fn flashback_applies(z: &ZoneChange) -> bool {
    z.flashback && z.is_card && z.from.is(ZoneKind::Stack) && !z.to.is(ZoneKind::Exile)
}

/// "If that spell would be put into your graveyard, exile it instead" (CR 614.1a, `ExileInstead`): of the spell leaving the
/// stack for its owner's graveyard and nowhere else, and for `ExileInstead::InstantOrSorcery` only while it is an instant
/// or a sorcery spell, as it now is (CR 709.3b, 716.3b: a half, an Adventure or a face cast is judged by its own types).
/// Each of the spell's is its own effect (`ExileInsteads`).
fn exile_instead_applies(cx: &Cx, z: &ZoneChange, e: ExileInstead) -> bool {
    if !z.is_card || !z.from.is(ZoneKind::Stack) || !z.to.is(ZoneKind::Graveyard) || !z.exile_instead.contains(e) {
        return false;
    }
    match e {
        ExileInstead::Never => false,
        ExileInstead::Spell | ExileInstead::Dream | ExileInstead::Plot | ExileInstead::BottomOfLibrary => true,
        ExileInstead::InstantOrSorcery => {
            let chars = cx.chars(z.object);
            chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
        }
    }
}

/// A counterspell's "if that spell is countered this way, put it [there] instead of into that player's graveyard" (CR 701.6a,
/// 614.1a): of the countered spell's move off the stack to its graveyard. A self-replacement effect, it applies before any other
/// (CR 614.15, 616.1a), so "exile it instead" of a move to the graveyard (the spell's own, Rest in Peace's) has nothing left to
/// replace, while flashback's exile "instead of putting it anywhere else" still does (Memory Lapse's ruling).
fn countered_to_applies(z: &ZoneChange) -> bool {
    z.countered_to.is_some() && z.from.is(ZoneKind::Stack) && z.to.is(ZoneKind::Graveyard)
}

/// The rules' "instead of putting it into its owner's graveyard as it resolves" for the way a spell was cast: an Adventure's
/// exile (CR 716.3d), an Omen's shuffle (CR 721.3d), rebound's exile (CR 702.88a) - of a card, as it would be put into its
/// graveyard from the stack. Once another effect has sent it elsewhere, none of them applies any more (CR 616.1f).
fn resolving_to_graveyard(z: &ZoneChange) -> bool {
    z.is_card && z.from.is(ZoneKind::Stack) && z.to.is(ZoneKind::Graveyard)
}

fn resolving_applies(z: &ZoneChange) -> bool {
    (z.adventure || z.omen || z.rebound) && resolving_to_graveyard(z)
}

/// "Exile it instead of putting it anywhere else" (CR 702.84a): a permanent marked so, or that has the ability now
/// (CR 613.1f), leaving the battlefield for any zone but exile.
fn unearth_applies(cx: &Cx, z: &ZoneChange) -> bool {
    let has_ability = || {
        crate::layers::exile_on_leave_given_possible(cx.cards(), cx.s())
            && cx.chars(z.object).abilities().any(|a| matches!(cx.cards().ability(a), AbilityDef::ExileOnLeave(_)))
    };
    z.from.is(ZoneKind::Battlefield) && !z.to.is(ZoneKind::Exile) && (cx.s().obj(z.object).exile_on_leave || has_ability())
}

/// CR 122.1h: a permanent with a finality counter that would be put into a graveyard from the battlefield.
fn finality_applies(cx: &Cx, z: &ZoneChange) -> bool {
    z.from.is(ZoneKind::Battlefield) && z.to.is(ZoneKind::Graveyard) && cx.s().obj(z.object).counters(CounterKind::Finality) > 0
}

/// CR 718.6: a card with an Astrotorium card back (`CardDef::attraction_lights`) that would be put into a hand, a library or a
/// graveyard, from anywhere. A card is what it is whatever the permanent has become (a copy of something else), and a token
/// that is a copy of one has no card back.
fn astrotorium_applies(cx: &Cx, z: &ZoneChange) -> bool {
    matches!(z.to.kind(), ZoneKind::Hand | ZoneKind::Library | ZoneKind::Graveyard) && crate::attractions::card_back(cx, z.object)
}

/// CR 701.19a, 614.8: "the next time [it] would be destroyed", a permanent with a regeneration shield that would be destroyed
/// (CR 701.8a: moved from the battlefield to its owner's graveyard). Once another effect has sent it elsewhere, the event is
/// no destruction any more (CR 614.6), and the shield does not apply.
fn regeneration_applies(cx: &Cx, z: &ZoneChange) -> bool {
    z.destroy
        && !z.regenerated
        && !z.shielded
        && z.from.is(ZoneKind::Battlefield)
        && z.to.is(ZoneKind::Graveyard)
        && cx.s().effects.iter().any(|e| e.kind == EffectKind::RegenerationShield && e.affected == z.object)
        && !crate::static_rules::cant_be_regenerated(cx, cx.cards(), z.object)
}

/// Whether an effect a spell or ability made would regenerate a permanent that can't be regenerated (CR 701.19c: "neither ...
/// regeneration shields ... are applied"): destroyed by an effect that says so, or under a rule that says so. Such a shield
/// (Debt of Loyalty's, which does more than `EffectKind::RegenerationShield` as it is used) is then neither offered nor used up.
fn regenerates_what_cant_be(cx: &Cx, proposal: &Proposal, apply: impl FnOnce(&mut Proposal)) -> bool {
    let Proposal::ZoneChange(before) = proposal else { return false };
    if !before.destruction() || before.destroy && !crate::static_rules::cant_be_regenerated(cx, cx.cards(), before.object) {
        return false;
    }
    let mut after = *proposal;
    apply(&mut after);
    matches!(after, Proposal::ZoneChange(z) if z.regenerated && !before.regenerated)
}

/// CR 122.1c: "if this permanent would be destroyed as the result of an effect, instead remove a shield counter from it": a
/// permanent with a shield counter that an effect that says "destroy" would put into its owner's graveyard (CR 701.8a-b). Not a
/// sacrifice, and not a destruction by lethal damage or deathtouch (state-based actions, CR 704.5g-h): the rulings. Once another
/// effect has sent it elsewhere, the event is no destruction any more (CR 614.6), and the counter does not apply.
fn shield_destroy_applies(cx: &Cx, z: &ZoneChange) -> bool {
    matches!(z.reason, ZoneReason::Destroy | ZoneReason::DestroyNoRegen)
        && !z.regenerated
        && !z.shielded
        && z.from.is(ZoneKind::Battlefield)
        && z.to.is(ZoneKind::Graveyard)
        && cx.s().obj(z.object).counters(CounterKind::Shield) > 0
}

/// CR 122.1c: "if damage would be dealt to this permanent, prevent that damage and remove a shield counter from it": damage
/// to a permanent with a shield counter, or to one whose counter has applied to this damage event already (`DamageEvent::shielded`:
/// one replacement for the simultaneous event, CR 120.4). Unpreventable damage is still dealt and the counter still removed
/// (the rulings).
fn shield_damage_applies(cx: &Cx, d: &DamageEvent) -> Option<ObjectId> {
    let Target::Object(id) = d.target else { return None };
    (d.amount > 0 && live(cx.s(), id) && (d.shielded == Some(id) || cx.s().obj(id).counters(CounterKind::Shield) > 0)).then_some(id)
}

fn leaving_applies(cx: &Cx, z: &ZoneChange) -> bool {
    z.from.is(ZoneKind::Battlefield) && (unearth_applies(cx, z) || finality_applies(cx, z) || regeneration_applies(cx, z) || shield_destroy_applies(cx, z))
}

/// The card whose replacement effects `id` has: `card_of`, but for a permanent about to enter, judged as it would exist on
/// the battlefield (CR 614.12), the card it would have there (a copy's), as whether it would have lost its abilities is
/// (`Query::lost_all_abilities`).
fn source_card(cx: &Cx, id: ObjectId) -> CardId {
    match &cx.entering {
        Some(w) if w.object == id => w.chars.text,
        _ => card_of(cx, id),
    }
}

/// The card whose definition a permanent's abilities come from: the card it copies, if it copies one, or the face that is up
/// (CR 712.6c-e: a double-faced permanent with its back face up has only that face's abilities), or the one whose text box it got in
/// an exchange (CR 612.5).
fn card_of(cx: &Cx, id: ObjectId) -> CardId {
    cx.cards().text_card(cx.s(), cx.s().obj(id))
}

/// Whether `obj`'s text may be more than its card's (`CardTable::texts`): it has copiable values of its own, as a merged
/// permanent has (CR 702.140e), or it is a Room with an unlocked door (CR 709.5). Nearly no object is, and there is nothing
/// more to walk.
fn has_more_text(obj: &Obj) -> bool {
    obj.copy.is_some() || obj.marks.doors != 0 || obj.text != 0
}

/// The definitions `id`'s printed replacement and prevention effects come from (`source_card`), and, for a merged permanent,
/// each of its other components' (CR 702.140e, `CardTable::texts`), and for a Room each of its unlocked doors' (CR 709.5): a
/// printed effect's index counts through them all, in this order.
fn source_text_ids<'a>(cx: &'a Cx, id: ObjectId) -> impl Iterator<Item = CardId> + 'a {
    let entering = matches!(&cx.entering, Some(w) if w.object == id);
    let first = source_card(cx, id);
    let obj = cx.s().obj(id);
    let rest = if entering || !has_more_text(obj) { None } else { Some(cx.cards().texts(cx.s(), obj).skip(1)) };
    let got = entering_texts(cx, id).map(|(card, _)| card);
    std::iter::once(first).chain(rest.into_iter().flatten()).chain(got)
}

/// The cards of `source_text_ids`, each with the link an effect printed on it is asked with (CR 607.1): none for the text the
/// object has, a merged permanent's other component's own (`CardTable::component_link`), so that component's effect reads
/// what its own card exiled or chose.
fn source_texts_linked<'a>(cx: &'a Cx, id: ObjectId) -> impl Iterator<Item = (CardId, Option<Linked>)> + 'a {
    let entering = matches!(&cx.entering, Some(w) if w.object == id);
    let first = (source_card(cx, id), None);
    let rest = if entering || !has_more_text(cx.s().obj(id)) { None } else { Some(cx.cards().texts_linked(cx.s(), id).skip(1)) };
    std::iter::once(first).chain(rest.into_iter().flatten()).chain(entering_texts(cx, id))
}

/// The texts but the first `id` would have as it enters (`ops::entering_texts`), while it is judged as it would exist: a merged
/// permanent's other components' - one it is a copy of, or whose text box it got (CR 612.5) - and a Room's unlocked doors'. None for
/// nearly every one.
fn entering_texts<'a>(cx: &'a Cx, id: ObjectId) -> impl Iterator<Item = (CardId, Option<Linked>)> + 'a {
    let entering = cx.entering.as_ref().filter(|w| w.object == id);
    entering
        .into_iter()
        .flat_map(|w| crate::ops::entering_texts(cx, &w.entering).skip(1))
        .map(move |(card, component)| (card, component.map(|c| cx.cards().component_link(cx.s(), id, c))))
}

/// A source's printed replacement or prevention effect (`printed_replacements`, `printed_preventions`): its definition, the
/// link it is asked with, and its place in the text of the card it is printed on, the `k`th of that card's of its kind.
#[derive(Clone, Copy)]
struct Printed<T: 'static> {
    def: &'static T,
    by: Option<Linked>,
    card: CardId,
    k: usize,
}

impl<T> Printed<T> {
    /// What it is asked as, of `source` under `controller`: the static ability it is (CR 614.1, 615.1), by its place in its
    /// card's text (`RuleList` `kind`), and its link.
    fn asker(&self, cx: &Cx, source: ObjectId, controller: PlayerId, kind: RuleList) -> Asker {
        Asker::rule(cx.cards(), cx.s(), source, controller, self.by, self.card, kind, self.k)
    }
}

/// `id`'s printed replacement effects (`source_texts`), numbered as `Candidate::index` names them. Of a permanent about to enter,
/// judged as it would exist (CR 614.12), those that function in a graveyard are the ones of the card it still is there, whatever
/// text it enters with (CR 614.4: an effect replaces an event only if it exists before it), and come first.
fn printed_replacements<'a>(cx: &'a Cx, id: ObjectId) -> impl Iterator<Item = Printed<ReplacementDef>> + 'a {
    let entering = matches!(&cx.entering, Some(w) if w.object == id);
    let of = |(card, by): (CardId, Option<Linked>)| cx.cards().get(card).replacements.iter().enumerate().map(move |(k, def)| Printed { def, by, card, k });
    let there = (entering && cx.s().obj(id).zone.is(ZoneKind::Graveyard)).then(|| (card_of(cx, id), None));
    there.into_iter().flat_map(of).filter(|p| p.def.in_graveyard)
        .chain(source_texts_linked(cx, id).flat_map(of).filter(move |p| !(entering && p.def.in_graveyard)))
}

/// `id`'s printed prevention effects, numbered through its definitions as `printed_replacements` are.
fn printed_preventions<'a>(cx: &'a Cx, id: ObjectId) -> impl Iterator<Item = Printed<PreventionDef>> + 'a {
    source_texts_linked(cx, id)
        .flat_map(|(card, by)| cx.cards().get(card).preventions.iter().enumerate().map(move |(k, def)| Printed { def, by, card, k }))
}

fn nothing_applies(_: &dyn Query, _: &Asker, _: &Proposal) -> bool {
    false
}

fn nothing_done(_: &dyn Query, _: &Asker, _: &mut Proposal) {}

fn nothing_prevented(_: &dyn Query, _: &Asker, _: &DamageEvent) -> bool {
    false
}

/// What a printed effect a candidate named is, once its source no longer has it - one of a merged permanent's components
/// whose text an earlier part of the event changed: it applies to nothing and does nothing.
static NO_REPLACEMENT: ReplacementDef = ReplacementDef {
    fixed_mana: None,
    mana_types: None,
    hint: "",
    kind: ReplacementKind::ZoneChange,
    own_everywhere: false,
    applies: nothing_applies,
    apply: nothing_done,
    alternatives: &[],
    then: None,
    draws: 0,
    proliferates: 0,
    wins: false,
    enters_as: None,
    damage: None,
    plus: None,
    chosen: None,
    optional: None,
    in_graveyard: false,
    by_rule: false,
};

static NO_PREVENTION: PreventionDef = PreventionDef { hint: "", applies: nothing_prevented, amount: PreventionAmount::All, then: None };

/// `id`'s printed replacement effect `index` (`printed_replacements`), and the link it is asked with.
fn printed_replacement(cx: &Cx, id: ObjectId, index: u8) -> &'static ReplacementDef {
    printed_replacements(cx, id).nth(index as usize).map_or(&NO_REPLACEMENT, |p| p.def)
}

/// The link `id`'s printed replacement effect `index` is asked with (`printed_replacements`).
fn printed_link(cx: &Cx, id: ObjectId, index: u8) -> Option<Linked> {
    printed_replacements(cx, id).nth(index as usize).and_then(|p| p.by)
}

/// What `id`'s printed replacement effect `index` is asked as under `controller` (`Printed::asker`): None where `id` no longer
/// has it (`NO_REPLACEMENT`, which does nothing).
fn printed_asker(cx: &Cx, id: ObjectId, index: u8, controller: PlayerId) -> Option<Asker> {
    printed_replacements(cx, id).nth(index as usize).map(|p| p.asker(cx, id, controller, RuleList::Replacements))
}

/// A replacement or prevention effect `id` was given as an ability (`AbilityDef::Replacement`, `AbilityDef::Prevention`): its
/// definition, and how `id` has it.
struct Given<T: 'static> {
    def: &'static T,
    held: GivenReplacement,
}

impl<T> Given<T> {
    fn asker(&self, source: ObjectId, controller: PlayerId) -> Asker {
        Asker::ability(source, controller, self.held.instance, self.held.by)
    }

    /// Reads the text that gave it until the guard drops (`Cx::ability_text`), as every function of it is asked.
    fn text<'a>(&self, cx: &'a Cx, source: ObjectId) -> Option<crate::AbilityText<'a>> {
        self.held.words.map(|words| cx.ability_text(source, || words))
    }
}

/// The replacement effects `id` was given as abilities (CR 613.1f, 614.1), each instance one (CR 113.2c): those among its
/// abilities once layer 6 is done, so one a later "loses all abilities" took is gone, and one given after an older loss is there
/// though what `id` prints is not (CR 613.7). A permanent about to enter has those it would have on the battlefield, each
/// acquired as it would be there (CR 614.12, `ops::WouldExist::replacements`).
/// Asked only where one might have been given (`layers::replacement_given_possible`).
fn given_replacements(cx: &Cx, id: ObjectId) -> Vec<Given<ReplacementDef>> {
    given_effects(cx, id, |ability| match ability {
        AbilityDef::Replacement(given) => Some(&given.rule),
        _ => None,
    })
}

/// The prevention effects `id`, a permanent, was given as abilities (CR 613.1f, 615.1), as `given_replacements` are.
fn given_preventions(cx: &Cx, id: ObjectId) -> Vec<Given<PreventionDef>> {
    given_effects(cx, id, |ability| match ability {
        AbilityDef::Prevention(given) => Some(&given.rule),
        _ => None,
    })
}

fn given_effects<T>(cx: &Cx, id: ObjectId, of: fn(&'static AbilityDef) -> Option<&'static T>) -> Vec<Given<T>> {
    let cards = cx.cards();
    let held = match &cx.entering {
        Some(w) if w.object == id => w.replacements.to_vec(),
        _ => crate::layers::given_replacements(cards, cx.s(), &cx.g.log, id, &cx.chars_ref(id)),
    };
    held.into_iter().filter_map(|held| of(cards.ability(held.instance.ability)).map(|def| Given { def, held })).collect()
}

/// The given replacement effect `c` is, if it is one its source still has.
fn given_replacement(cx: &Cx, c: Candidate) -> Option<Given<ReplacementDef>> {
    let Origin::Given(instance) = c.origin else { return None };
    given_replacements(cx, c.source).into_iter().find(|given| given.held.instance == instance)
}

/// The given prevention effect `instance` of `source` is, if it still has it.
fn given_prevention_held(cx: &Cx, source: ObjectId, instance: AbilityInstance) -> Option<Given<PreventionDef>> {
    given_preventions(cx, source).into_iter().find(|given| given.held.instance == instance)
}

/// The definition of the static ability's prevention effect `key` names: printed, or given its source. One the source no longer
/// has applies to nothing.
fn static_prevention(cx: &Cx, key: Applied) -> &'static PreventionDef {
    match key.2 {
        Origin::GivenPrevention(instance) => match cx.cards().ability(instance.ability) {
            AbilityDef::Prevention(given) => &given.rule,
            _ => &NO_PREVENTION,
        },
        _ => printed_prevention(cx, key.0, key.1),
    }
}

/// The definition of `c`, a replacement effect of a static ability of its source: printed, or given it.
fn static_replacement(cx: &Cx, c: Candidate) -> &'static ReplacementDef {
    match c.origin {
        Origin::Given(instance) => match cx.cards().ability(instance.ability) {
            AbilityDef::Replacement(given) => &given.rule,
            _ => &NO_REPLACEMENT,
        },
        _ => printed_replacement(cx, c.source, c.index),
    }
}

/// What `c`, a static ability's replacement effect, is asked as under `controller`: None where its source no longer has it.
fn static_asker(cx: &Cx, c: Candidate, controller: PlayerId) -> Option<Asker> {
    match c.origin {
        Origin::Given(_) => given_replacement(cx, c).map(|given| given.asker(c.source, controller)),
        _ => printed_asker(cx, c.source, c.index, controller),
    }
}

/// The words `c`'s functions are asked in, where they are not its source's own now (`GivenReplacement::words`).
fn static_words(cx: &Cx, c: Candidate) -> Option<Words> {
    if !cx.s().text_changed { None } else { given_replacement(cx, c).and_then(|given| given.held.words) }
}

/// Reads the text `c` is of until the guard drops: the one that gave it, or, with none, its source's own as the caller reads it.
fn static_text<'a>(cx: &'a Cx, c: Candidate) -> Option<crate::AbilityText<'a>> {
    static_words(cx, c).map(|words| cx.ability_text(c.source, || words))
}

/// Whether an object could now have a replacement effect of `kind` it was given (`given_among`), but for one off the battlefield
/// that has it as a copy effect's exception.
fn given_possible(cx: &Cx, kind: ReplacementKind) -> bool {
    given_among(cx, 1 << kind as u32, None)
}

/// Whether an object could now have an effect of one of `kinds` (`AbilityDef::given_as`) it was given (`layers::replacement_given_possible`),
/// the exception of a copy effect over the event's `subject`, or over the permanent it would enter as, among what gives one (CR
/// 707.9a).
fn given_among(cx: &Cx, kinds: u32, subject: Option<ObjectId>) -> bool {
    let cards = cx.cards();
    cards.any_granted_replacements & kinds != 0
        && (crate::layers::replacement_given_possible(cards, cx.s(), kinds)
            || subject.is_some_and(|id| cx.s().obj(id).copy.is_some_and(|c| crate::layers::exception_gives_replacement(cards, &c, kinds)))
            || cx.entering.as_ref().is_some_and(|w| {
                w.replacements.iter().any(|held| cards.ability(held.instance.ability).given_as() & kinds != 0)
            }))
}

/// Whether the copy effect `copy`, which a permanent enters with, brings it replacement effects: what it copies prints, or an
/// exception gives it (CR 707.9a).
pub(crate) fn copy_replaces(cx: &Cx, copied: CardId, copy: &Copiable) -> bool {
    cx.cards().replaces[copied.0 as usize] || cx.s().merged_sources(copy).iter().any(|v| cx.cards().replaces[v.card.0 as usize]) || crate::layers::exception_gives_replacement(cx.cards(), copy, !0)
}

/// `id`'s printed prevention effect `index` (`printed_preventions`).
fn printed_prevention(cx: &Cx, id: ObjectId, index: u8) -> &'static PreventionDef {
    printed_preventions(cx, id).nth(index as usize).map_or(&NO_PREVENTION, |p| p.def)
}

/// The instances of absorb `id` has (CR 702.64a, 702.64c), each by its card's definition, numbered as `Candidate::index` names them:
/// whichever permanents or effects gave them, wherever those are now. None, with nothing worked out, where nothing could have.
fn absorbs(cx: &Cx, id: ObjectId) -> impl Iterator<Item = &'static AbsorbDef> {
    let abilities = if crate::layers::absorb_given_possible(cx.cards(), cx.s()) { cx.chars(id).abilities } else { [None; cantrip_state::MAX_ABILITIES] };
    let cards = cx.cards();
    abilities.into_iter().flatten().filter_map(|a| match cards.ability(a) {
        AbilityDef::Absorb(absorb) => Some(absorb),
        _ => None,
    })
}

/// What is left for the prevention effect `key` to prevent of this damage, one that prevents a specific amount of what one source
/// deals at one time (CR 615.10, 702.64b): `capacity`, worked out as it first applies to the event, less what it has prevented.
fn allowance_left(cx: &mut Cx, key: Applied, d: &DamageEvent, capacity: impl Fn(&Cx) -> u32) -> u32 {
    let scope = DamageScope::of(d);
    let (capacity, spent) = cx.damage.as_ref().and_then(|c| c.allowance(key, scope)).unwrap_or_else(|| (capacity(cx), 0));
    if let Some(context) = cx.damage.as_mut() {
        context.freeze(key, scope, capacity);
    }
    capacity - spent
}

/// What a lasting replacement effect `e` (`EffectKind::Replacement`, `ReplacementRule`) is asked as, of `source`: the effect
/// of its card's `granted_replacements` it is (`static_rules::lasting_instance`). None for any other effect.
fn granted_asker(cx: &Cx, source: ObjectId, e: &ContinuousEffect) -> Option<Asker> {
    let (EffectKind::Replacement { card, index, .. } | EffectKind::ReplacementRule { card, index, .. }) = e.kind else { return None };
    let instance = crate::static_rules::lasting_instance(cx, RuleList::GrantedReplacements, card, usize::from(index));
    Some(Asker::ability(source, e.controller, instance, None))
}

/// What a lasting prevention effect of `card`'s `granted_preventions` (`EffectKind::Prevention`) is asked as.
fn granted_prevention_asker(cx: &Cx, e: &ContinuousEffect, card: CardId, index: u8) -> Asker {
    crate::static_rules::lasting_asker(cx, e, RuleList::GrantedPreventions, card, usize::from(index))
}

/// Whether a lasting replacement effect about `affected` has that object still: it is live (CR 400.7), or it is the token
/// `proposal` puts onto the battlefield, which is in no zone until it has entered (CR 111.1). One that a copy of a permanent spell
/// becomes has the effects of the spell (CR 608.3f, `ops::carry_effects`).
fn still_about(state: &GameState, affected: ObjectId, proposal: &Proposal) -> bool {
    live(state, affected) || matches!(proposal, Proposal::ZoneChange(z) if z.object == affected && z.to.is(ZoneKind::Battlefield))
}

/// Whether any effect could apply to an event about `subject`: a permanent with replacements, or the subject's own
/// card, which has some that function from every zone. The guard that keeps the hot path free of replacement work.
pub(crate) fn possible(cx: &Cx, subject: Option<ObjectId>) -> bool {
    if cx.s().commander && subject.is_some_and(|id| cx.s().obj(id).commander) {
        return true;
    }
    let cards = cx.cards();
    // An effect a spell or ability made, which lasts (CR 611.2), or the absorb one gave.
    if cx.s().effects.iter().any(|e| match e.kind {
        EffectKind::Replacement { .. } | EffectKind::ReplacementRule { .. } | EffectKind::Prevention { .. } => true,
        EffectKind::AddAbility(a) => cards.grants_absorb[a.card.0 as usize],
        _ => false,
    }) {
        return true;
    }
    // One an object was given as an ability: those that function in a graveyard are looked for only by the events they replace
    // (`graveyard_replaces`).
    if given_among(cx, !ReplacementDef::GIVEN_IN_GRAVEYARD, subject) {
        return true;
    }
    if !cards.any_replaces {
        return false;
    }
    subject.is_some_and(|id| cards.replaces[source_card(cx, id).0 as usize])
        || cx.s().battlefield().iter().copied().chain(emblems(cx)).any(|id| cards.texts(cx.s(), cx.s().obj(id)).any(|c| cards.replaces[c.0 as usize]))
}

/// The emblems in the command zone, whose replacement and prevention effects function there (CR 113.6p, 114.4) as a permanent's
/// do on the battlefield: Ajani Steadfast's.
fn emblems<'a>(cx: &'a Cx) -> impl Iterator<Item = ObjectId> + 'a {
    cx.s().zone(Zone::COMMAND).iter().copied().filter(|&id| cx.cards().is_emblem(cx.s().obj(id)))
}

/// The sources of the effects that would apply to `player` paying `amount` life now (CR 119.4, 614.1a): judged on the payment
/// as it would be made, nothing applied. None where nothing would replace it.
pub(crate) fn paying_life_replacers(cx: &Cx, player: PlayerId, amount: u32) -> Vec<ObjectId> {
    let amount = -i32::try_from(amount).unwrap_or(i32::MAX);
    if !possible(cx, None) {
        return Vec::new();
    }
    candidates(cx, &Proposal::LifeChange(LifeChange::paying(player, amount)), &[], None, [None; 8]).into_iter().map(|c| c.source).collect()
}

/// Whether a card in `player`'s graveyard - a token there is none (CR 108.2b) - has an ability that replaces events of `kind` there,
/// their draws (CR 702.52a: dredge), their learning (Retriever Phoenix) or any move to the battlefield (Dearly Departed), or could
/// have been given one (CR 613.1f).
fn graveyard_replaces(cx: &Cx, player: PlayerId, kind: ReplacementKind) -> bool {
    let cards = cx.cards();
    cards.any_replaces
        && cx.s().graveyard_cards(player).any(|id| {
            let card = card_of(cx, id);
            cards.replaces[card.0 as usize] && cards.get(card).replacements.iter().any(|r| r.in_graveyard && r.kind == kind)
        })
        || crate::layers::replacement_given_possible(cards, cx.s(), ReplacementDef::GIVEN_IN_GRAVEYARD) && cx.s().graveyard_cards(player).next().is_some()
}

/// Whether a card in any player's graveyard could replace a move to the battlefield from there (CR 113.6b: Dearly Departed). Asked
/// beside `possible`, and only as something enters: no other event meets such an effect.
pub(crate) fn graveyards_replace_entries(cx: &Cx) -> bool {
    cx.s().seats().any(|player| graveyard_replaces(cx, player, ReplacementKind::ZoneChange))
}

/// Whether every draw `player` has left of the instruction under way changes nothing (CR 121.4, 121.6): the library has no
/// cards in it (CR 108.2b: a token there is none), and each effect that would replace the next draw (CR 121.6a), one of the
/// effects not yet applied to the event these draws are part of (`Cx::lineage`, CR 614.5), does nothing but turn it into
/// draws of this same player's, or into none (`only_redraws`) - an unrelated replacement effect in the game does not
/// defeat the stop, only one that applies to this draw does (Hullbreacher, Laboratory Maniac; never dredge, which needs
/// cards in the library, CR 702.52b). Then, with the game
/// otherwise just as it is (nothing those effects do changes it), every draw left and every draw those effects make of it
/// is replaced by more of the same or attempted from the empty library, which draws nothing, triggers nothing (no card
/// is drawn: "whenever you draw a card" and the history's count of cards drawn see none, CR 614.6) and changes nothing
/// once an attempt has been made: the player has attempted to draw from it (CR 704.5b) - or no draw can happen at all
/// (CR 121.2b, 614.17c). Nor does any if one of the effects replaces the draw with nothing (Living Conundrum's "skip that
/// draw", or Laboratory Maniac's "you win the game instead" while the win can't happen - Platinum Angel's "your opponents
/// can't win the game" - which still replaces the draw, the ruling): it applies to every one of those draws in turn until
/// it has replaced it, so none is ever attempted. K "draw two cards instead" make one draw 2^K (CR 614.5); from an empty
/// library all but the first attempt are these, and Mathemagics's 2^X draws from one under Platinum Angel all but the first.
/// Only where those effects are one, or one set of identical effects (`identical_sets`, RX-12): not making a draw skips the
/// questions that would order them at it (CR 616.1), which the owner's ruling lets go unasked between identical effects
/// alone - with different ones (a doubler and the skip) the draws are made and every order asked. Once the game has ended no
/// draw is made at all (CR 104.1, `ops::draw_cards`).
pub fn draws_only_repeat_an_attempt_from_an_empty_library(cx: &Cx, player: PlayerId) -> bool {
    if cx.s().library_top(player).is_some() {
        return false;
    }
    let attempted = cx.s().player(player).drew_from_empty || crate::static_rules::cant_draw(cx, cx.cards(), player, 1);
    // A card in the graveyard whose ability replaces draws (dredge) is judged with the rest, by `candidates`: dredge needs
    // cards in the library to mill (CR 702.52b), so it never replaces a draw from an empty one.
    if !graveyard_replaces(cx, player, ReplacementKind::Draw) && !possible(cx, None) {
        return attempted;
    }
    let draw = Proposal::Draw(CardDraw { player, replaced: false });
    let found = candidates(cx, &draw, &cx.lineage, None, [None; 8]);
    // Not making the draws left skips the questions that order the effects at each of them (CR 616.1). The owner's ruling
    // (2026-11-29, RX-12): identical replacement effects with no choice in them are ordered without asking - the question's
    // own judgment (`identical_sets`), so a draw it would ask nothing at is the only one left unmade. Different effects -
    // Thought Reflection's and Alhammarret's Archive's, a doubler and Living Conundrum's skip - are the player's to order at
    // each draw, so the draws are made and the questions asked.
    if found.len() > 1 && identical_sets(cx, std::slice::from_ref(&draw), &found, &|_, _, _| true).len() > 1 {
        return false;
    }
    let mut skips = false;
    for c in found {
        match only_redraws(cx, &c, &draw) {
            Some(skip) => skips |= skip,
            None => return false,
        }
    }
    attempted || skips
}

/// What an effect that would replace `draw` makes of it, where that is only draws of the same player's: `Some(true)` where
/// it replaces the draw with none (Living Conundrum's, and Laboratory Maniac's `ReplacementDef::wins` while its controller
/// can't win, `ops::can_win`), `Some(false)` where with draws of that player's (Thought Reflection's `ReplacementDef::draws`);
/// `None` where it does anything else or may (a "you may", a `then`, a win that can happen, a lasting effect a spell or
/// ability made, any of the rules' own). A printed effect does nothing to the game but reshape the event (a query) and what
/// its `then`, `draws` and `wins` say.
fn only_redraws(cx: &Cx, c: &Candidate, draw: &Proposal) -> Option<bool> {
    let Proposal::Draw(CardDraw { player, .. }) = *draw else { return None };
    let _others = cx.others_text();
    if !is_static(c.origin) {
        return None;
    }
    let def = static_replacement(cx, *c);
    if def.then.is_some() || def.optional.is_some() || static_controller(cx, *c, draw) != player {
        return None;
    }
    // A win that would happen ends the game; one that can't does nothing (`ops::win_game`), and nothing the draws left do
    // changes whether it can.
    if def.wins && crate::ops::can_win(cx, player) {
        return None;
    }
    let asker = static_asker(cx, *c, player)?;
    let _text = static_text(cx, *c);
    let mut after = *draw;
    def.reshape(cx, &asker, &mut after);
    match after {
        Proposal::Draw(d) if d.player == player => Some(d.replaced && def.draws == 0),
        _ => None,
    }
}

fn subject_of(proposal: &Proposal) -> Option<ObjectId> {
    match proposal {
        Proposal::ZoneChange(z) => Some(z.object),
        Proposal::Counters(c) => Some(c.object),
        // The permanent tapped for mana. Its own `own_everywhere` effects are looked at where a cost has moved it (a
        // sacrificed Treasure's): no printed card has one of this kind, which would function from its new zone here.
        // Mana added otherwise is about none: its source is a spell resolving, or none at all.
        Proposal::ManaProduction(m) => m.tapped.then_some(m.permanent),
        Proposal::Connive(c) => Some(c.creature),
        Proposal::Explore(e) => Some(e.creature),
        Proposal::Untap(u) => Some(u.permanent),
        Proposal::Tap(t) => Some(t.permanent),
        Proposal::LoyaltyLoss(l) => Some(l.permanent),
        Proposal::CombatDamageAssignment(a) => Some(a.creature),
        Proposal::DrawInstruction(_)
        | Proposal::Draw(_)
        | Proposal::Proliferate(_)
        | Proposal::GameLoss(_)
        | Proposal::Mill(_)
        | Proposal::Scry(_)
        | Proposal::Learn(_)
        | Proposal::SpellCopies(_)
        | Proposal::TokenCreation(_)
        | Proposal::PlayerCounters(_)
        | Proposal::LifeChange(_) => None,
        Proposal::Damage(d) => match d.target {
            Target::Object(id) => Some(id),
            _ => None,
        },
    }
}

/// "You" for an effect: its controller; for an effect of the very permanent entering, the player it enters under
/// (CR 110.2a, 614.12).
fn controller_of(cx: &Cx, source: ObjectId, proposal: &Proposal) -> PlayerId {
    match proposal {
        Proposal::ZoneChange(z) if z.object == source => z.controller,
        Proposal::Counters(c) if c.object == source && c.entering => c.controller,
        _ => cx.s().obj(source).controller,
    }
}

/// The player CR 616.1 gives the choice to: whose permanent it is (the player it enters under), or who would draw.
fn affected(cx: &Cx, proposal: &Proposal) -> PlayerId {
    match proposal {
        Proposal::Damage(d) => match d.target {
            Target::Player(p) => p,
            Target::Object(id) => cx.s().obj(id).controller,
            _ => cx.s().turn.active,
        },
        Proposal::ZoneChange(z) => z.controller,
        Proposal::Counters(c) => c.controller,
        Proposal::PlayerCounters(c) => c.player,
        Proposal::DrawInstruction(d) => d.player,
        Proposal::Draw(d) => d.player,
        Proposal::Mill(m) => m.player,
        Proposal::Scry(s) => s.player,
        Proposal::Learn(l) => l.player,
        Proposal::LoyaltyLoss(l) => l.controller,
        Proposal::SpellCopies(c) => c.copier,
        // Whoever controls the conniving creature (last controlled, CR 701.50b), who is the one that draws and discards.
        Proposal::Connive(c) => cx.s().obj(c.creature).controller,
        // Whoever controls the exploring creature (last controlled, CR 701.44c), who is the one that reveals and decides.
        Proposal::Explore(e) => cx.s().obj(e.creature).controller,
        // The player who would proliferate, the one whose action it is.
        Proposal::Proliferate(p) => p.player,
        Proposal::GameLoss(l) => l.player,
        Proposal::TokenCreation(t) => t.controller,
        Proposal::LifeChange(l) => l.player,
        // "If multiple replacement effects would modify the mana an ability you control produces, choose one to apply"
        // (Damping Sphere's ruling): the player who tapped the permanent for it.
        Proposal::ManaProduction(m) => m.player,
        Proposal::Untap(u) => u.controller,
        Proposal::Tap(t) => t.controller,
        Proposal::CombatDamageAssignment(a) => a.controller,
    }
}

/// The one order in which what happens to several players, or to things of several players, at one time is asked about: the
/// active player's first, then each other player's in turn order (CR 101.4, 616.1), what is one player's staying in the order
/// it was listed. `players` is who each is asked of, in that listed order; the answer the places in it in the order to ask, or
/// None where they are in turn order already, as they are where one player has them all: nothing is made for the common event.
pub(crate) fn in_turn_order(cx: &Cx, players: impl Iterator<Item = PlayerId> + Clone) -> Option<Vec<usize>> {
    let turn = |p: PlayerId| turns_away(cx, p);
    if players.clone().map(turn).is_sorted() {
        return None;
    }
    let turns: Vec<u8> = players.map(turn).collect();
    let mut order: Vec<usize> = (0..turns.len()).collect();
    order.sort_by_key(|&at| turns[at]);
    Some(order)
}

/// How many players choose before `player` when all do at one time (CR 101.4), those who have left the game counted with them.
fn turns_away(cx: &Cx, player: PlayerId) -> u8 {
    let players = cx.s().players.len() as u8;
    (player.0 + players - cx.s().turn.active.0) % players
}

/// Every effect that applies to the event and has not been applied to it yet (CR 614.5), in a deterministic order:
/// by source, then by the order the card lists them.
fn candidates(cx: &Cx, proposal: &Proposal, applied: &[Applied], entry: Option<&Entering>, commander_declined_to: [Option<Zone>; 8]) -> Vec<Candidate> {
    let mut found = candidates_for(cx, proposal, applied, entry, commander_declined_to, &|_| Some(*proposal));
    // The card components of a merged permanent that is a token, moved as cards (`ops::move_together`): only an effect that
    // applies to a "card" put into a zone without also including tokens moves them (CR 731.3e). One that applies to the
    // permanent's move applies to it, and so to all its components (CR 731.3d) - never a second time, to them alone.
    if let Proposal::ZoneChange(z) = *proposal
        && z.is_card
        && !found.is_empty()
        && cx.s().obj(z.object).token
    {
        let permanent = Proposal::ZoneChange(ZoneChange { is_card: false, ..z });
        let its = candidates_for(cx, &permanent, applied, entry, commander_declined_to, &|_| Some(permanent));
        found.retain(|c| !its.contains(c));
    }
    found
}

/// The lasting effects that change under whose control an object enters or a token is created (`GrantedReplacementDef::whose_control`),
/// each with its place and its definition.
fn whose_control_effects<'a>(cx: &'a Cx, kind: ReplacementKind) -> impl Iterator<Item = (&'a ContinuousEffect, u8, &'static GrantedReplacementDef)> + 'a {
    let cards = cx.cards();
    cx.s().effects.iter().filter_map(move |e| {
        let (EffectKind::Replacement { card, index, .. } | EffectKind::ReplacementRule { card, index, .. }) = e.kind else { return None };
        let def = &cards.get(card).granted_replacements[usize::from(index)];
        (def.whose_control && def.kind == kind).then_some((e, index, def))
    })
}

/// Whether an effect that changes under whose control an object enters (or a token is created, as `kind` says) lasts now: the
/// guard that keeps every other entry and creation free of `next_whose_control`.
pub(crate) fn whose_control_may_change(cx: &Cx, kind: ReplacementKind) -> bool {
    whose_control_effects(cx, kind).next().is_some()
}

/// What `next_whose_control` applies.
pub(crate) enum WhoseControl {
    /// The entering permanent's own text (`CardDef::enters_under`), for its caller to apply.
    Own,
    /// A lasting effect: it enters, or is created, under this player's control. `one_of_several`: other such effects applied too.
    Player { under: PlayerId, one_of_several: bool },
}

/// The next replacement of whose control an object would enter under, or a token would be created under (CR 616.1b): those come
/// before the event's other replacements, one after another until none applies (CR 616.1f), each once (CR 614.5, `applied`). The
/// player under whose control it would be as `proposal` stands chooses among several (CR 616.1), so two opposing effects may take
/// it to and fro. `own` is the entering object and the text whose own replacement of this kind has not had its turn. None gives
/// it to a player who has left the game (CR 800.4b).
pub(crate) fn next_whose_control(cx: &mut Cx, proposal: &Proposal, own: Option<(ObjectId, CardId)>, applied: &mut Vec<Applied>) -> Option<WhoseControl> {
    loop {
        let mut found: Vec<(Candidate, WhoseControl)> = own
            .map(|(source, card)| (Candidate { source, index: 0, origin: Origin::Enters(card) }, WhoseControl::Own))
            .into_iter()
            .collect();
        {
            // Each effect's own text, its source's now (`Cx::own_text`).
            let _others = cx.others_text();
            for (e, index, def) in whose_control_effects(cx, proposal.kind()) {
                let origin = Origin::Granted(e.timestamp);
                if (!e.kind.outlives_affected() && matches!(e.kind, EffectKind::Replacement { .. }) && !still_about(cx.s(), e.affected, proposal))
                    || applied.contains(&(e.source, index, origin))
                {
                    continue;
                }
                let Some(asker) = granted_asker(cx, e.source, e) else { continue };
                let reads = WithWords::effect(cx, e);
                if !(def.applies)(&reads, &asker, e.affected, proposal) {
                    continue;
                }
                let mut after = *proposal;
                (def.apply)(&reads, &asker, e.affected, &mut after);
                let player = affected(cx, &after);
                if cx.s().in_game(player) {
                    found.push((Candidate { source: e.source, index, origin }, WhoseControl::Player { under: player, one_of_several: false }));
                }
            }
        }
        let several = found.len() > 1;
        let pick = match found.len() {
            0 => return None,
            1 => 0,
            _ => {
                let offered: Vec<Candidate> = found.iter().map(|&(c, _)| c).collect();
                match choose(cx, proposal, &offered) {
                    Some(pick) => pick,
                    // A player conceded at the question: what is left is looked for again.
                    None => continue,
                }
            }
        };
        let (Candidate { source, index, origin }, mut whose) = found.swap_remove(pick);
        if let WhoseControl::Player { one_of_several, .. } = &mut whose {
            *one_of_several = several;
            applied.push((source, index, origin));
        }
        return Some(whose);
    }
}

/// Tokens of one run of a creation (`token_batch`) whose controller is being settled (`created_under_whom`).
struct Unsettled {
    /// The run they are of, and the place of the first of them in the creation.
    run: usize,
    start: usize,
    creation: TokenCreation,
    applied: Vec<Applied>,
}

/// Under whose control the tokens of one creation are created (CR 616.1b), before anything else replaces them: Crafty Cutpurse's
/// "each token that would be created under an opponent's control this turn is created under your control instead". That is about each
/// token, so where several such effects apply the player under whose control a token would be created chooses for it alone (CR 616.1,
/// 700.1; the ruling), and one player's tokens may go to different players: a run is split into those of each. They are all looked at
/// once, in turn order (CR 101.4), before the effects that apply to the tokens as they then are (CR 616.1f). The player who would have
/// created them still creates and owns them (`TokenCreation::creator`, CR 111.2). Whether any changed hands.
fn created_under_whom(cx: &mut Cx, groups: &mut Vec<TokenCreation>, starts: &mut Vec<usize>) -> bool {
    if !whose_control_may_change(cx, ReplacementKind::TokenCreation) {
        return false;
    }
    let mut pending: Vec<Unsettled> = groups
        .iter()
        .zip(starts.iter())
        .enumerate()
        .map(|(run, (&creation, &start))| Unsettled { run, start, creation, applied: cx.lineage.clone() })
        .collect();
    let mut settled: Vec<Unsettled> = Vec::with_capacity(pending.len());
    while !pending.is_empty() {
        let order = in_turn_order(cx, pending.iter().map(|p| p.creation.controller));
        let mut again: Vec<Unsettled> = Vec::new();
        for n in 0..pending.len() {
            let Unsettled { run, mut start, mut creation, ref applied } = pending[order.as_ref().map_or(n, |order| order[n])];
            while creation.count > 0 {
                let mut applied = applied.clone();
                let Some(WhoseControl::Player { under, one_of_several }) = next_whose_control(cx, &Proposal::TokenCreation(creation), None, &mut applied) else {
                    settled.push(Unsettled { run, start, creation, applied });
                    break;
                };
                // One effect alone does the same to every token of the run; a choice among several is made for one token.
                let count = if one_of_several { 1 } else { creation.count };
                again.push(Unsettled { run, start, creation: TokenCreation { controller: under, count, ..creation }, applied });
                start += count as usize;
                creation.count -= count;
            }
        }
        pending = again;
    }
    settled.sort_by_key(|p| p.start);
    let changed = settled.iter().any(|p| p.creation.controller != groups[p.run].controller);
    groups.clear();
    starts.clear();
    let mut last_run = None;
    for p in settled {
        match groups.last_mut() {
            Some(last) if last_run == Some(p.run) && last.controller == p.creation.controller => last.count += p.creation.count,
            _ => {
                groups.push(p.creation);
                starts.push(p.start);
                last_run = Some(p.run);
            }
        }
    }
    changed
}

/// Formation may retain independent replacement histories within one source/recipient event (CR 614.5, 700.1).
/// Each effect is tested against exactly the quantity whose lineage still permits that effect. Other proposal kinds
/// use the original proposal unchanged; availability, source text, redirection legality and candidate order stay here.
fn candidates_for(cx: &Cx, proposal: &Proposal, applied: &[Applied], entry: Option<&Entering>, commander_declined_to: [Option<Zone>; 8], select: &dyn Fn(Applied) -> Option<Proposal>) -> Vec<Candidate> {
    // Each effect's own text, its source's now (`Cx::own_text`).
    let _others = cx.others_text();
    // Damage that has been prevented in full is no event any more: nothing is left to replace (CR 615.1); nor is a draw that
    // an effect has replaced, which never happens (CR 614.6).
    if let Proposal::Damage(d) = proposal
        && d.amount == 0
    {
        return Vec::new();
    }
    if let Proposal::Draw(d) = proposal
        && d.replaced
    {
        return Vec::new();
    }
    // Nor is a proliferate an effect has replaced (CR 614.6): the proliferates it makes instead are events of their own.
    if let Proposal::Proliferate(p) = proposal
        && p.replaced
    {
        return Vec::new();
    }
    // Nor is a loss an effect has replaced (CR 614.6).
    if let Proposal::GameLoss(l) = proposal
        && l.replaced
    {
        return Vec::new();
    }
    // Nor is learning an effect has replaced (CR 614.6).
    if let Proposal::Learn(l) = proposal
        && l.replaced
    {
        return Vec::new();
    }
    // Nor are counters of which none are left to put.
    if let Proposal::Counters(c) = proposal
        && c.counts.iter().all(|&n| n <= 0)
    {
        return Vec::new();
    }
    // Nor is an untap an effect has replaced with something else (CR 614.6).
    if let Proposal::Untap(u) = proposal
        && !u.untaps
    {
        return Vec::new();
    }
    // Nor is a move a regeneration shield, a shield counter or another replacement effect replaced by nothing (CR 614.6).
    if let Proposal::ZoneChange(z) = proposal
        && (z.regenerated || z.shielded || z.replaced)
    {
        return Vec::new();
    }
    // A counterspell's "instead of into that player's graveyard" replaces its own effect: a self-replacement effect, applied
    // before any other (CR 614.15, 616.1a). The others are judged again of where it sends the spell (CR 616.1f).
    if let Proposal::ZoneChange(z) = proposal
        && !applied.contains(&(z.object, 0, Origin::CounteredTo))
        && countered_to_applies(z)
    {
        return vec![Candidate { source: z.object, index: 0, origin: Origin::CounteredTo }];
    }
    let cards = cx.cards();
    let kind = proposal.kind();
    let subject = subject_of(proposal);
    // Damage a prevention effect may prevent (CR 615.12): where it can't be, only those with more to do all the same apply.
    let preventable = match proposal {
        Proposal::Damage(d) => crate::ops::damage_can_be_prevented(cx, d.source, d.target, d.combat),
        _ => false,
    };
    let mut found = Vec::new();
    // Where the object is: on the battlefield, or an emblem in the command zone (`Field`), its own card elsewhere
    // (`Own`), or a card in a graveyard whose abilities function there (`Graveyard`, CR 702.52a).
    #[derive(PartialEq)]
    enum At {
        Field,
        Own,
        Graveyard,
    }
    // Whether an object could have been given one that replaces such an event (CR 613.1f), where it functions in a graveyard and
    // where it doesn't.
    let given = given_among(cx, 1 << kind as u32, subject);
    let given_in_graveyard = matches!(kind, ReplacementKind::Draw | ReplacementKind::Learn | ReplacementKind::ZoneChange) && crate::layers::replacement_given_possible(cards, cx.s(), ReplacementDef::GIVEN_IN_GRAVEYARD);
    // Or a prevention effect (CR 615.1).
    let given_prevention = kind == ReplacementKind::Damage && given_among(cx, ReplacementDef::GIVEN_PREVENTION, subject);
    // Whether a static ability's prevention effect meets this damage. One that uses up a counter for each 1 damage has one left
    // for it; damage that can't be prevented meets only those with more to do, which still applies (CR 615.12).
    let prevention_meets = |id: ObjectId, def: &PreventionDef| match def.amount {
        PreventionAmount::CounterForEach(kind) => counters_left(cx, id, kind) > 0,
        _ => preventable || def.then.is_some(),
    };
    // Mana not produced by a permanent tapped for mana meets only the effects that say they are of any mana (CR 106.12b, 614.1a).
    let untapped = matches!(proposal, Proposal::ManaProduction(m) if !m.tapped);
    let mut consider = |id: ObjectId, at: At| {
        if untapped {
            return;
        }
        // A permanent about to enter is judged as it would exist on the battlefield (CR 614.12): the card its replacements
        // of its own are read from is the one it would have there (a copy's), as its abilities are whether it would have
        // lost them (`Query::lost_all_abilities`).
        // A permanent that has lost all its abilities has no replacement effects (CR 613.1f), but those given it since (CR 613.7).
        // What functions in a graveyard is of the card as it is there, though it is the one about to enter.
        let prints = if at == At::Graveyard {
            cards.replaces[card_of(cx, id).0 as usize] && !crate::layers::lost_all_abilities(cards, cx.s(), &cx.g.log, id)
        } else {
            source_text_ids(cx, id).any(|c| cards.replaces[c.0 as usize]) && !cx.lost_all_abilities(id)
        };
        let given = if at == At::Graveyard { given_in_graveyard } else { given };
        // A static ability's prevention effects function only while its permanent is on the battlefield (CR 604.1), an emblem's in
        // the command zone (CR 114.4).
        let given_prevention = given_prevention && at == At::Field;
        if !prints && !given && !given_prevention {
            return;
        }
        // "You" for an ability of a card in a graveyard is its owner (CR 108.4a: it has no controller).
        let controller = if at == At::Graveyard { cx.s().obj(id).owner } else { controller_of(cx, id, proposal) };
        let functions = |def: &ReplacementDef| match at {
            At::Field => !def.in_graveyard,
            At::Own => def.own_everywhere,
            At::Graveyard => def.in_graveyard,
        };
        // Each instance it was given is an effect of its own (CR 113.2c, 616.1).
        if given {
            for given in given_replacements(cx, id) {
                let (def, origin) = (given.def, Origin::Given(given.held.instance));
                if def.kind != kind || !functions(def) || applied.contains(&(id, 0, origin)) {
                    continue;
                }
                let Some(selected) = select((id, 0, origin)) else { continue };
                let asker = given.asker(id, controller);
                let _text = given.text(cx, id);
                if def.applies_to(cx, &asker, &selected)
                    && valid_redirection(cx, &selected, |after| def.reshape(cx, &asker, after))
                {
                    found.push(Candidate { source: id, index: 0, origin });
                }
            }
        }
        if given_prevention {
            for given in given_preventions(cx, id) {
                let (def, origin) = (given.def, Origin::GivenPrevention(given.held.instance));
                if !prevention_meets(id, def) || applied.contains(&(id, 0, origin)) {
                    continue;
                }
                let Some(Proposal::Damage(selected)) = select((id, 0, origin)) else { continue };
                let _text = given.text(cx, id);
                if (def.applies)(cx, &given.asker(id, controller), &selected) {
                    found.push(Candidate { source: id, index: 0, origin });
                }
            }
        }
        if !prints {
            return;
        }
        for (index, printed) in printed_replacements(cx, id).enumerate() {
            let (index, def) = (index as u8, printed.def);
            if def.kind != kind || !functions(def) || applied.contains(&(id, index, Origin::Printed)) {
                continue;
            }
            let Some(selected) = select((id, index, Origin::Printed)) else { continue };
            let asker = printed.asker(cx, id, controller, RuleList::Replacements);
            if def.applies_to(cx, &asker, &selected)
                && valid_redirection(cx, &selected, |after| def.reshape(cx, &asker, after))
            {
                found.push(Candidate { source: id, index, origin: Origin::Printed });
            }
        }
        if let Proposal::Damage(_) = proposal
            && at == At::Field
        {
            for (index, printed) in printed_preventions(cx, id).enumerate() {
                let (index, def) = (index as u8, printed.def);
                if prevention_meets(id, def)
                    && !applied.contains(&(id, index, Origin::Prevention))
                    && let Some(Proposal::Damage(selected)) = select((id, index, Origin::Prevention))
                    && (def.applies)(cx, &printed.asker(cx, id, controller, RuleList::Preventions), &selected)
                    && !cards.lost_prevention(&cx.s().effects, id, def) {
                    found.push(Candidate { source: id, index, origin: Origin::Prevention });
                }
            }
        }
    };
    // What a permanent entering has devoured is gone, though it is sacrificed only once those entering with it have chosen too.
    let devoured = cx.g.devouring.as_deref().unwrap_or_default();
    for &id in cx.s().battlefield() {
        if live(cx.s(), id) && !devoured.contains(&id) {
            consider(id, At::Field);
        }
    }
    for id in emblems(cx) {
        consider(id, At::Field);
    }
    // The subject's own effects that function in every zone (CR 113.6b), when it is not on the battlefield already.
    if let Some(id) = subject
        && !cx.s().obj(id).zone.is(ZoneKind::Battlefield)
    {
        consider(id, At::Own);
    }
    // The graveyard of the player who would draw, whose cards' dredge replaces their draws (CR 702.52a), or learn: a token still there
    // as they would is no card (CR 108.2b).
    if let Proposal::Draw(CardDraw { player, .. }) | Proposal::Learn(Learn { player, .. }) = *proposal
        && graveyard_replaces(cx, player, kind)
    {
        for id in cx.s().graveyard_cards(player) {
            consider(id, At::Graveyard);
        }
    }
    // Every graveyard whose cards replace moves to the battlefield (CR 113.6b: Dearly Departed).
    if let Proposal::ZoneChange(z) = proposal
        && z.to.is(ZoneKind::Battlefield)
    {
        for player in cx.s().seats().filter(|&player| graveyard_replaces(cx, player, kind)) {
            for id in cx.s().graveyard_cards(player) {
                consider(id, At::Graveyard);
            }
        }
    }
    // The replacement effects spells and abilities made, still lasting (CR 611.2): one about an object ends with it.
    for e in &cx.s().effects {
        // One about a source of damage, of damage to whom it names (`to`) or dealt to whom it names instead (`into`), outlives
        // that source (CR 609.7a).
        let (card, index, outlives, to) = match e.kind {
            EffectKind::Replacement { card, index, to, .. } => (card, index, e.kind.outlives_affected(), to),
            EffectKind::ReplacementRule { card, index, .. } => (card, index, true, Target::None),
            // A prevention effect a spell or ability made (CR 615.3): of damage to whom it names, if it names anyone, and of
            // the damage its definition describes. One about an object ends with it (CR 400.7).
            EffectKind::Prevention { card, index, to, .. } => {
                // Damage that can't be prevented it applies to only for the rest of what it does (CR 615.12).
                if let Proposal::Damage(d) = proposal
                    && (preventable || cards.get(card).granted_preventions[index as usize].applies_unprevented())
                    && (to == Target::None || to == d.target)
                    && (e.kind.outlives(e.affected) || live(cx.s(), e.affected))
                    && !applied.contains(&(e.source, index, Origin::GrantedPrevention(e.timestamp)))
                {
                    let def = &cards.get(card).granted_preventions[index as usize];
                    let asker = granted_prevention_asker(cx, &e, card, index);
                    let reads = WithWords::effect(cx, &e);
                    if let Some(Proposal::Damage(selected)) = select((e.source, index, Origin::GrantedPrevention(e.timestamp)))
                        && (def.applies)(&reads, &asker, e.affected, &selected) {
                        found.push(Candidate { source: e.source, index, origin: Origin::GrantedPrevention(e.timestamp) });
                    }
                }
                continue;
            }
            _ => continue,
        };
        if !outlives && !still_about(cx.s(), e.affected, proposal) {
            continue;
        }
        let def = &cards.get(card).granted_replacements[index as usize];
        // "The next X damage" with X 0 redirects none.
        if def.counted && e.kind.replacement_value() == 0 {
            continue;
        }
        if def.kind != kind || untapped && !def.any_mana || applied.contains(&(e.source, index, Origin::Granted(e.timestamp))) {
            continue;
        }
        // Whose control it is under was settled before any of these (CR 616.1b, `next_whose_control`).
        if def.whose_control {
            continue;
        }
        let asker = crate::static_rules::lasting_asker(cx, &e, RuleList::GrantedReplacements, card, usize::from(index));
        let reads = WithWords::effect(cx, &e);
        let Some(selected) = select((e.source, index, Origin::Granted(e.timestamp))) else { continue };
        // Damage to whom it names, as the effects applied so far have left it (CR 616.1f).
        if to != Target::None && !matches!(selected, Proposal::Damage(d) if d.target == to) {
            continue;
        }
        if (def.applies)(&reads, &asker, e.affected, &selected)
            && valid_redirection(cx, &selected, |after| (def.apply)(&reads, &asker, e.affected, after))
            && !regenerates_what_cant_be(cx, &selected, |after| (def.apply)(&reads, &asker, e.affected, after))
        {
            // An optional partial redirect cannot be offered when its destination has left (CR 614.9).
            // Preview only this combination; `apply_granted` checks the same components when applying it.
            if let (Some(_), Some(damage), Proposal::Damage(before)) = (def.optional, def.damage, selected) {
                let mut after = selected;
                (def.apply)(&reads, &asker, e.affected, &mut after);
                normalize(&mut after);
                if let Proposal::Damage(after) = after {
                    let components = damage(&reads, &asker, e.affected, &before, &after);
                    if !valid_damage_components(cx, &selected, &components) { continue; }
                }
            }
            found.push(Candidate { source: e.source, index, origin: Origin::Granted(e.timestamp) });
        }
    }
    found.sort_by_key(|c| (c.source, c.index, c.origin));
    // The entering permanent's own replacements still to apply (CR 614.12), ordered with the rest (CR 616.1), while it still
    // enters - judged as it would exist with those applied so far, which may have taken its abilities (CR 613.1f). Offered
    // first, as they were printed on it.
    if let (Some(e), Proposal::ZoneChange(z)) = (entry, proposal)
        && z.object == e.object
        && z.to.is(ZoneKind::Battlefield)
        && !cx.entering.as_ref().is_some_and(|w| w.object == e.object && w.lost)
    {
        let own = e.own.map(|card| Candidate { source: e.object, index: 0, origin: Origin::Enters(card) });
        // Those of a copy's exceptions, which stay with it if its text box is exchanged, may apply before that (CR 616.1e).
        let exceptions = crate::ops::exceptions_before_exchange(cx, e).map(|text| Candidate { source: e.object, index: 1, origin: Origin::Enters(text) });
        let after_own = usize::from(own.is_some()) + usize::from(exceptions.is_some());
        found.splice(0..0, own.into_iter().chain(exceptions));
        // An instance of riot it would have and that has not applied yet (CR 702.136b), judged as it would exist with those
        // applied so far (CR 616.1f): one its own "as this enters" gives it applies after that one. Offered after its own.
        if let Some(w) = cx.entering.as_ref().filter(|w| w.object == e.object) {
            let applied_riot = applied.iter().filter(|&&(source, _, origin)| source == e.object && origin == Origin::Riot).count();
            if usize::from(w.chars.riot) > applied_riot {
                found.insert(after_own, Candidate { source: e.object, index: 0, origin: Origin::Riot });
            }
        }
    }
    // Each "enters with ... counters" ability it would have there with those applied so far (CR 614.12, 616.1f), printed or given:
    // one it would have lost is not among its abilities.
    if let (Some(e), Proposal::ZoneChange(z)) = (entry, proposal)
        && z.object == e.object
        && z.to.is(ZoneKind::Battlefield)
        && let Some(w) = cx.entering.as_ref().filter(|w| w.object == e.object)
    {
        let under = Entering { controller: z.controller, tapped: z.tapped, ..*e };
        found.extend(
            crate::ops::enters_with(cx, &w.chars, &under, |a, i| applied.contains(&(e.object, i, Origin::EntersWith(a))))
                .into_iter()
                .map(|(ability, index, ..)| Candidate { source: e.object, index, origin: Origin::EntersWith(ability) }),
        );
    }
    // The counters the effect putting it onto the battlefield gives it if it's one of what that effect names (CR 614.1c,
    // `Entering::counters_if`), ordered with the rest (CR 616.1): offered while, as it would exist with those applied so far
    // (CR 614.12, 616.1f), it would get some - a copy effect it enters with already over it (CR 616.1c). Not an ability of
    // its own, so one it would have lost its abilities there still has it.
    if let (Some(e), Proposal::ZoneChange(z)) = (entry, proposal)
        && z.object == e.object
        && z.to.is(ZoneKind::Battlefield)
        && let Some((counters, words)) = e.counters_if
        && let Some(w) = cx.entering.as_ref().filter(|w| w.object == e.object)
        && counters.counters(&w.chars, words).iter().any(|&n| n > 0)
    {
        found.push(Candidate { source: e.object, index: 0, origin: Origin::CountersIf });
    }
    // The counters it enters with because of what it is (CR 306.5b, 310.4b, 715.3a), ordered with the rest (CR 616.1): offered
    // while, as it would exist with those applied so far (CR 614.12, 616.1f), it has the ability that gives them. Offered first,
    // as that is the order its controller almost always wants: one that makes it something else takes them.
    if let (Some(e), Proposal::ZoneChange(z)) = (entry, proposal)
        && z.object == e.object
        && z.to.is(ZoneKind::Battlefield)
        && !applied.contains(&(e.object, 0, Origin::Intrinsic))
        && let Some(w) = cx.entering.as_ref().filter(|w| w.object == e.object)
        && crate::ops::intrinsic_counters(cx, &w.entering, Some(&w.chars)).iter().any(|&n| n > 0)
    {
        found.insert(0, Candidate { source: e.object, index: 0, origin: Origin::Intrinsic });
    }
    // The discarded card's own madness (CR 702.35a), ordered with the rest (CR 616.1). It is offered first, as the
    // order its owner almost always wants: declining the cast still puts the card into the graveyard, where the other
    // effects meet it again. A player or bot who takes the first offer keeps the madness.
    // Of several madness abilities the owner chooses the one that exiles it, each an effect of its own.
    if let Proposal::ZoneChange(z) = proposal
        && madness_applies(cx, z)
    {
        let each = (0..crate::static_rules::madness(cx, cx.cards(), z.object).len()).map(|i| Candidate { source: z.object, index: i as u8, origin: Origin::Madness });
        found.splice(0..0, each.filter(|c| !applied.contains(&(c.source, c.index, c.origin))));
    }
    // A spell's own replacements of its leaving the stack (CR 702.34a, 614.1a), ordered with the rest (CR 616.1): of the spell
    // itself, which is what the player ordering them is shown. Offered first, as the order its controller almost always wants.
    if let Proposal::ZoneChange(z) = proposal {
        if cx.s().commander && (z.to.is(ZoneKind::Hand) || z.to.is(ZoneKind::Library)) {
            for (index, (identity, _)) in commander_components(cx, z.object).into_iter().enumerate().take(8) {
                if commander_declined_to[index] != Some(z.to)
                    && !z.commander_components.contains(&identity)
                {
                    found.insert(0, Candidate { source: z.object, index: index as u8, origin: Origin::Commander });
                }
            }
        }
        // Each "exile it instead" its own (CR 616.1): Goliath Daydreamer's and Lilah's on one spell are both offered.
        for (index, &e) in ExileInsteads::ALL.iter().enumerate().rev() {
            if !applied.contains(&(z.object, index as u8, Origin::ExileInstead)) && exile_instead_applies(cx, z, e) {
                found.insert(0, Candidate { source: z.object, index: index as u8, origin: Origin::ExileInstead });
            }
        }
        if !applied.contains(&(z.object, 0, Origin::Flashback)) && flashback_applies(z) {
            found.insert(0, Candidate { source: z.object, index: 0, origin: Origin::Flashback });
        }
        // The rules' own for how it was cast, as it resolves (CR 716.3d, 721.3d, 702.88a), and for a permanent leaving the
        // battlefield (CR 702.84a, 122.1h, 701.19a): of the object itself, offered first.
        let own = [
            (resolving_to_graveyard(z) && z.adventure, Origin::Adventure),
            (resolving_to_graveyard(z) && z.omen, Origin::Omen),
            (resolving_to_graveyard(z) && z.rebound, Origin::Rebound),
            (unearth_applies(cx, z), Origin::Unearth),
            (finality_applies(cx, z), Origin::Finality),
            (regeneration_applies(cx, z), Origin::Regeneration),
            (shield_destroy_applies(cx, z), Origin::ShieldCounter),
        ];
        for (applies, origin) in own {
            if applies && !applied.contains(&(z.object, 0, origin)) {
                found.insert(0, Candidate { source: z.object, index: 0, origin });
            }
        }
        // As often as the event would still put the card where it can't be (CR 718.6, an exception to CR 614.5).
        if astrotorium_applies(cx, z) {
            found.insert(0, Candidate { source: z.object, index: 0, origin: Origin::Astrotorium });
        }
    }
    // A permission's "each land played this way enters tapped" (CR 614.1d), ordered with the rest (CR 616.1): it is of the
    // land itself, which is what the player ordering them is shown.
    if let Proposal::ZoneChange(z) = proposal
        && !applied.contains(&(z.object, 0, Origin::PlayedTapped))
        && played_tapped_applies(cx, z)
    {
        found.push(Candidate { source: z.object, index: 0, origin: Origin::PlayedTapped });
    }
    // A shield counter of the permanent the damage would now be dealt to (CR 122.1c), ordered with the effects that would change
    // it (CR 616.1): of the permanent itself, which is what the player ordering them is shown.
    if let Proposal::Damage(d) = proposal
        && let Some(id) = shield_damage_applies(cx, d)
        && !applied.contains(&(id, 0, Origin::ShieldCounter))
        && select((id, 0, Origin::ShieldCounter)).is_some()
    {
        found.insert(0, Candidate { source: id, index: 0, origin: Origin::ShieldCounter });
    }
    // The absorb of the creature the damage would now be dealt to (CR 702.64a), each instance ordered with the other effects
    // that would change it (CR 616.1).
    if let Proposal::Damage(d) = proposal
        && preventable
        && let Target::Object(id) = d.target
        && live(cx.s(), id)
    {
        for (index, _) in absorbs(cx, id).enumerate() {
            let key = (id, index as u8, Origin::Absorb);
            if !applied.contains(&key) && select(key).is_some() {
                found.push(Candidate { source: id, index: index as u8, origin: Origin::Absorb });
            }
        }
    }
    // Protection of whoever the damage would now be dealt to (CR 702.16e), ordered with the effects that would change it
    // (CR 616.1): prevented first, nothing is redirected; redirected first, it is judged again at its new recipient. It is
    // offered first, as the order the protected player almost always wants. Only asked about where some other effect
    // applies too: alone, `damage_event` prevents the damage itself. Protections from several qualities of the source are as
    // good as one, and one is offered, unless something could tell which prevents it (`tells_effects_apart`).
    if let Proposal::Damage(d) = proposal {
        let each = crate::settle::listened(cx, &cx.cards().damage_prevented);
        if each || !found.is_empty() {
            let mut protections = crate::ops::protections_prevent(cx, d.source, d.target, d.combat);
            if !each {
                protections.truncate(1);
            }
            if !found.is_empty() || protections.len() > 1 {
                let keys = protections.into_iter().map(|(by, quality)| (by, 0, Origin::Protection(quality)));
                let offered: Vec<_> = keys.filter(|key| !applied.contains(key) && select(*key).is_some()).collect();
                found.splice(0..0, offered.into_iter().map(|(source, index, origin)| Candidate { source, index, origin }));
            }
        }
    }
    // Stun counters' replacement of the untap (CR 122.1d), ordered with the effects that would change it (CR 616.1): of the
    // permanent itself, which is what the player ordering them is shown.
    if let Proposal::Untap(u) = proposal
        && !applied.contains(&(u.permanent, 0, Origin::Stun))
        && cx.s().obj(u.permanent).counters(CounterKind::Stun) > 0
    {
        found.insert(0, Candidate { source: u.permanent, index: 0, origin: Origin::Stun });
    }
    // A card discarded to pay a cost that specifies a characteristic of it can't pay it from a hidden zone it was put into
    // unrevealed (CR 701.9c): an effect that would put it there is not offered, and it goes where the others leave it.
    if let Proposal::ZoneChange(z) = proposal
        && z.pays_characteristic
    {
        found.retain(|c| {
            let mut after = *proposal;
            reshape(cx, c, &mut after);
            !matches!(after, Proposal::ZoneChange(a) if matches!(a.to.kind(), ZoneKind::Hand | ZoneKind::Library) && !a.reveal)
        });
    }
    found
}

/// The physical commander cards among a permanent's components, in component order. Replacement choices index this
/// filtered list, so any number of ordinary components before them cannot hide a commander from the replacement queue.
fn commander_components(cx: &Cx, object: ObjectId) -> Vec<(ObjectId, bool)> {
    match crate::merge::components(cx, object) {
        Some(parts) => parts.into_iter().filter_map(|part| part.commander_id.map(|id| (id, part.top))).collect(),
        None => cx.s().obj(object).commander_id.map(|id| vec![(id, true)]).unwrap_or_default(),
    }
}

/// The lasting replacement effect a spell or ability made (CR 611.2) that has this timestamp, with its definition: one of
/// the `granted_replacements` of the card the effect names, whatever its source has become since.
fn granted<'a>(cx: &'a Cx, timestamp: u32) -> Option<(&'a ContinuousEffect, &'static GrantedReplacementDef)> {
    let e = cx.s().effects.iter().find(|e| e.timestamp == timestamp)?;
    let (EffectKind::Replacement { card, index, .. } | EffectKind::ReplacementRule { card, index, .. }) = e.kind else { return None };
    Some((e, &cx.cards().get(card).granted_replacements[index as usize]))
}

/// The card among `id`'s definitions (`source_text_ids`) whose printed effect is number `index`, each definition holding
/// `count` of them: what `printed_prevention` numbers through.
fn printed_card(cx: &Cx, id: ObjectId, index: u8, count: fn(&CardDef) -> usize) -> Option<CardId> {
    let mut left = usize::from(index);
    for card in source_text_ids(cx, id) {
        let n = count(cx.cards().get(card));
        if left < n {
            return Some(card);
        }
        left -= n;
    }
    None
}

/// The card and the words of the text an effect's hint is written in, as the effect reads them (CR 612.1,
/// `RequestKind::ChooseReplacement::hint_words`): a static ability's, its source's words, in the card whose text has it;
/// a resolved effect's, the words it was made with (CR 611.2c), in its card; an entering permanent's own, its words. None
/// for a hint in a rule's own words - the core's, and a keyword's (`ReplacementDef::by_rule`).
fn hint_text(cx: &Cx, c: &Candidate) -> Option<(CardId, Words)> {
    match c.origin {
        Origin::Printed if !printed_replacement(cx, c.source, c.index).by_rule => {
            Some((printed_replacements(cx, c.source).nth(c.index as usize)?.card, Query::words(cx, c.source)))
        }
        Origin::Given(instance) if !static_replacement(cx, *c).by_rule => {
            Some((instance.ability.card, static_words(cx, *c).unwrap_or_else(|| Query::words(cx, c.source))))
        }
        Origin::Prevention => Some((printed_card(cx, c.source, c.index, |d| d.preventions.len())?, Query::words(cx, c.source))),
        Origin::GivenPrevention(instance) => {
            let given = if cx.s().text_changed { given_prevention_held(cx, c.source, instance).and_then(|given| given.held.words) } else { None };
            Some((instance.ability.card, given.unwrap_or_else(|| Query::words(cx, c.source))))
        }
        Origin::Granted(timestamp) | Origin::GrantedPrevention(timestamp) => {
            let e = cx.s().effects.iter().find(|e| e.timestamp == timestamp)?;
            match e.kind {
                EffectKind::Replacement { card, .. } | EffectKind::ReplacementRule { card, .. } | EffectKind::Prevention { card, .. } => {
                    Some((card, e.words))
                }
                _ => None,
            }
        }
        Origin::Enters(card) => Some((card, Query::words(cx, c.source))),
        _ => None,
    }
}

/// What an effect says it does, for the player who orders several (CR 616.1).
fn hint_of(cx: &Cx, proposal: &Proposal, c: &Candidate) -> &'static str {
    match c.origin {
        Origin::Printed | Origin::Given(_) => static_replacement(cx, *c).hint,
        Origin::Granted(timestamp) => granted(cx, timestamp).map_or("", |(_, def)| def.hint),
        Origin::Madness => match madness_of(cx, c.source, c.index).and_then(|m| m.granter) {
            Some((granter, i)) => cx.cards().get(granter).granted_madness[i as usize].text,
            None => MADNESS_HINT,
        },
        Origin::Commander => "put this commander into the command zone instead",
        Origin::Flashback => FLASHBACK_HINT,
        Origin::ExileInstead => match ExileInsteads::ALL.get(c.index as usize) {
            Some(ExileInstead::Dream) => DREAM_EXILE_HINT,
            Some(ExileInstead::Plot) => PLOT_EXILE_HINT,
            Some(ExileInstead::BottomOfLibrary) => BOTTOM_OF_LIBRARY_HINT,
            _ => EXILE_INSTEAD_HINT,
        },
        Origin::CounteredTo => countered_to_hint(match proposal {
            Proposal::ZoneChange(z) => z.countered_to,
            _ => None,
        }),
        Origin::Adventure => ADVENTURE_HINT,
        Origin::Omen => OMEN_HINT,
        Origin::Rebound => REBOUND_HINT,
        Origin::Unearth => UNEARTH_HINT,
        Origin::Finality => FINALITY_HINT,
        Origin::Astrotorium => ASTROTORIUM_HINT,
        Origin::Regeneration => REGENERATION_HINT,
        Origin::ShieldCounter if matches!(proposal, Proposal::Damage(_)) => SHIELD_DAMAGE_HINT,
        Origin::ShieldCounter => SHIELD_DESTROY_HINT,
        Origin::Protection(ProtectionQuality::Color(color)) => COLOR_PROTECTION_HINTS[color as usize],
        Origin::Protection(_) => PROTECTION_HINT,
        Origin::Prevention | Origin::GivenPrevention(_) => static_prevention(cx, (c.source, c.index, c.origin)).hint,
        Origin::Absorb => absorbs(cx, c.source).nth(c.index as usize).map_or("", |absorb| absorb.text),
        Origin::GrantedPrevention(timestamp) => match cx.s().effects.iter().find(|e| e.timestamp == timestamp).map(|e| e.kind) {
            Some(EffectKind::Prevention { card, index, .. }) => cx.cards().get(card).granted_preventions[index as usize].hint,
            _ => "",
        },
        Origin::PlayedTapped => PLAYED_TAPPED_HINT,
        // Offered on its own, an exception's is told from the text's by what the exception says.
        Origin::Enters(card) if c.index == 1 => cx.cards().get(card).text,
        Origin::Enters(card) => enters_hint(cx.cards().get(card)),
        Origin::Riot => RIOT_HINT,
        Origin::EntersWith(ability) => cx.cards().ability(ability).text(),
        Origin::CountersIf => COUNTERS_IF_HINT,
        Origin::Intrinsic => cx.entering.as_ref().map_or("", |w| intrinsic_hint(cx.card(crate::ops::entering_card(cx, &w.entering)))),
        Origin::Stun => STUN_HINT,
    }
}

/// Whether the effect prevents all the damage it applies to, uses nothing up and does nothing else: a static ability's
/// prevention of all of it, protection's, or a resolved effect that prevents all of it. Which of several such effects applies
/// first changes nothing but which one is recorded as having prevented it, so the affected player is not asked to order only
/// these (CR 616.1) unless something could tell (`tells_effects_apart`). One with more to do (CR 615.5) does it only if it is the one to prevent the damage.
fn prevents_all(cx: &Cx, c: &Candidate) -> bool {
    match c.origin {
        Origin::Protection(_) => true,
        Origin::Prevention | Origin::GivenPrevention(_) => {
            let def = static_prevention(cx, (c.source, c.index, c.origin));
            matches!(def.amount, PreventionAmount::All | PreventionAmount::AllOfEachSource) && def.then.is_none()
        }
        Origin::GrantedPrevention(timestamp) => cx.s().effects.iter().any(|e| {
            e.timestamp == timestamp
                && matches!(e.kind, EffectKind::Prevention { card, index, shield: Shield::All, .. }
                    if cx.cards().get(card).granted_preventions[index as usize].then.is_none()
                        && !cx.cards().get(card).granted_preventions[index as usize].gain_prevented
                        && cx.cards().get(card).granted_preventions[index as usize].portion.is_none())
        }),
        _ => false,
    }
}

/// What a printed replacement effect would make of the event, as `apply_printed` and `apply_each` would leave it, where it is
/// one that may be stacked with copies of itself without asking (`identical_sets`, RX-12): the effect of a static ability
/// of a permanent on the battlefield that does nothing but reshape the event and what its definition says it does as it
/// applies - no "you may" (`optional`), no choice of mana (`mana_types`) or of what it does (`alternatives`), no card code run on the game as it applies or
/// after (`then`), no damage or tokens added beside the event (`damage`, `plus`), not functioning from a
/// graveyard - and whose source is not what the event is about (nor the permanent entering), so the effect cannot be
/// telling itself from its copies by the event. Its controller's draws ("draw two cards instead", `draws`), proliferates
/// ("proliferate twice instead", `proliferates`, about the event's own source) and win ("you win the game instead", `wins`),
/// made as it applies, depend on nothing but its definition, that controller and the event, which the effects of one set
/// share (`same_effect`). `None` for any other.
fn stackable_probe(cx: &Cx, parts: &[Proposal], c: Candidate) -> Option<Vec<Proposal>> {
    if c.origin != Origin::Printed
        || !cx.s().obj(c.source).zone.is(ZoneKind::Battlefield)
        || cx.entering.as_ref().is_some_and(|w| w.object == c.source)
        || parts.iter().any(|p| subject_of(p) == Some(c.source))
    {
        return None;
    }
    let def = printed_replacement(cx, c.source, c.index);
    if def.optional.is_some() || def.mana_types.is_some() || !def.alternatives.is_empty() || def.then.is_some()
        || def.damage.is_some() || def.plus.is_some() || def.chosen.is_some() || def.in_graveyard
    {
        return None;
    }
    let asker = printed_asker(cx, c.source, c.index, static_controller(cx, c, &parts[0]))?;
    let mut out = Vec::with_capacity(parts.len());
    for &before in parts {
        let mut after = before;
        def.reshape(cx, &asker, &mut after);
        normalize(&mut after);
        // A redirection that can't be (CR 614.9) is the effect doing nothing: not one to stack unasked.
        if !valid_redirection(cx, &before, |p| *p = after) {
            return None;
        }
        note_counters_by(&before, &mut after, asker.controller);
        note_put_by(&before, &mut after, asker.controller);
        drop_replaced_arrival(&before, &mut after);
        note_sent_by(&before, &mut after, c.source);
        out.push(after);
    }
    Some(out)
}

/// Whether two printed replacement effects that may each be stacked unasked (`stackable_probe`) are the same effect, told
/// apart by nothing that effect can read (RX-12): the same ability (the same index through the same texts, so the same
/// definition, and asked with the same link, CR 607.1), with the same "you" (CR 109.5), of sources alike in every
/// characteristic (CR 613), in the words their text has (CR 612) and in everything else the permanents carry - counters,
/// choices made as they entered, the X and costs they were cast with, damage, tapped, attachments, designations - but what
/// only tells two objects apart: which object it is, its timestamp, whether it is a card or a token and what it copies
/// (its characteristics and its text are compared instead), when it came under its controller's control (summoning
/// sickness, CR 302.6) and the mana spent to cast it. Nor is anything of the sources kept outside their rows compared:
/// whether they are attacking or blocking, what is attached to them or exiled with them, the history of them. No
/// replacement effect `stackable_probe` lets through reads any of those of its own source; one that comes to must be told
/// apart here.
fn same_effect(cx: &Cx, parts: &[Proposal], a: Candidate, b: Candidate) -> bool {
    if a.index != b.index
        || !source_text_ids(cx, a.source).eq(source_text_ids(cx, b.source))
        || printed_link(cx, a.source, a.index) != printed_link(cx, b.source, b.index)
        || static_controller(cx, a, &parts[0]) != static_controller(cx, b, &parts[0])
    {
        return false;
    }
    let (x, mut y) = (cx.s().obj(a.source).clone(), cx.s().obj(b.source).clone());
    y.card = x.card;
    y.copy = x.copy;
    y.token = x.token;
    y.timestamp = x.timestamp;
    y.controlled_since = x.controlled_since;
    y.spent = x.spent;
    x == y && cx.chars(a.source) == cx.chars(b.source) && cx.words(a.source) == cx.words(b.source)
}

/// The applicable effects as the affected player chooses among them (CR 616.1), each set of identical ones one choice
/// (RX-12, the owner's ruling of 2026-11-29, #3448): effects that are the same effect (`same_effect`), stack unasked
/// (`stackable_probe`), and make the same of the event as it now is - with whatever else the caller's event needs them to
/// share (`alike`): the same parts of it to apply to. Swapping any two of a set, in any order with anything else, changes
/// nothing any player can see, so which of them applies first is not asked; once one has applied the rest are judged again
/// (CR 616.1f). Each set as its first member's index in `found` and how many it holds, in `found`'s order. Asked only of
/// two or more effects.
fn identical_sets(cx: &Cx, parts: &[Proposal], found: &[Candidate], alike: &dyn Fn(&Cx, Candidate, Candidate) -> bool) -> Vec<(usize, usize)> {
    let mut sets: Vec<(usize, usize, Option<Vec<Proposal>>)> = Vec::new();
    for (i, &c) in found.iter().enumerate() {
        let probe = stackable_probe(cx, parts, c);
        if probe.is_some()
            && let Some(set) = sets.iter_mut().find(|(first, _, made)| *made == probe && alike(cx, found[*first], c) && same_effect(cx, parts, found[*first], c))
        {
            set.1 += 1;
            continue;
        }
        sets.push((i, 1, probe));
    }
    sets.into_iter().map(|(first, n, _)| (first, n)).collect()
}

/// Whether it can make a difference where the intrinsic counters of the entering permanent (`intrinsic`, `Origin::Intrinsic`)
/// come among `others`, the other effects that apply to its entry now (CR 616.1). It can't where they and each of the others make
/// the same of it in either order, and so do each of the others and one that applies only once it has them (Deanna Troi's, of a
/// Kaito they make a creature): then every order with them before one of `others` has the outcome of one with them after it, and
/// they can wait. Judged again at each step (CR 616.1f). What can't be told without doing it (`outcomes`) is taken to make one.
fn intrinsic_order_matters(cx: &mut Cx, entry: Entry, applied: &[Applied], intrinsic: Candidate, others: &[Candidate], declined: &[Option<Zone>; 8]) -> bool {
    let differs = |cx: &mut Cx, one: &[Candidate], other: &[Candidate]| {
        let made = in_turn(cx, entry, applied, one, declined);
        made.is_none() || made != in_turn(cx, entry, applied, other, declined)
    };
    others.iter().any(|&c| differs(cx, &[intrinsic, c], &[c, intrinsic]))
        || applying_after(cx, entry, applied, intrinsic, others, declined)
            .into_iter()
            .any(|new| others.iter().any(|&c| differs(cx, &[intrinsic, new, c], &[intrinsic, c, new])))
}

/// An entry as the effects applied so far have made it: the zone change, and the rest of how it enters.
type Entry = (ZoneChange, Entering);

/// The permanent `entry` describes, judged as it would exist on the battlefield (CR 614.12), where it still enters.
fn judge(cx: &mut Cx, (z, e): &Entry) {
    cx.entering = None;
    if z.to.is(ZoneKind::Battlefield) {
        let mut entering =
            Entering { controller: z.controller, tapped: z.tapped, subtypes: z.subtypes, also_becomes: z.becomes, ..*e };
        crate::ops::add_counters(&mut entering, &z.counters);
        cx.entering = Some(crate::ops::WouldExist { given: z.counters, ..crate::ops::as_it_would_exist(cx, &entering) });
    }
}

/// The effects that apply to `entry` once `first` has, and are none of `others`.
fn applying_after(cx: &mut Cx, entry: Entry, applied: &[Applied], first: Candidate, others: &[Candidate], declined: &[Option<Zone>; 8]) -> Vec<Candidate> {
    let now = cx.entering.clone();
    let mut found = Vec::new();
    let mut applied = applied.to_vec();
    applied.push((first.source, first.index, first.origin));
    for made in outcomes(cx, &entry, first).unwrap_or_default() {
        judge(cx, &made);
        found.extend(candidates(cx, &Proposal::ZoneChange(made.0), &applied, Some(&made.1), *declined).into_iter().filter(|c| !others.contains(c)));
    }
    cx.entering = now;
    found
}

/// What `effects`, applied one after another, could make of `entry`, each where it still applies to what the ones before it made
/// of it (CR 616.1f): nothing is asked and nothing is done. `None` where that can't be told without doing it.
fn in_turn(cx: &mut Cx, entry: Entry, applied: &[Applied], effects: &[Candidate], declined: &[Option<Zone>; 8]) -> Option<Vec<Entry>> {
    let now = cx.entering.clone();
    let mut applied = applied.to_vec();
    let mut made = Some(vec![entry]);
    for &c in effects {
        let mut next = Some(Vec::new());
        for entry in made.unwrap_or_default() {
            judge(cx, &entry);
            let applies = candidates(cx, &Proposal::ZoneChange(entry.0), &applied, Some(&entry.1), *declined).contains(&c);
            match if applies { outcomes(cx, &entry, c) } else { Some(vec![entry]) } {
                Some(more) => next.iter_mut().for_each(|all| all.extend(&more)),
                None => next = None,
            }
        }
        made = next;
        if made.is_none() {
            break;
        }
        applied.push((c.source, c.index, c.origin));
    }
    cx.entering = now;
    // Sent elsewhere, nothing of how it would have entered is left.
    made.map(|all| all.into_iter().map(|(z, e)| (z, if z.to.is(ZoneKind::Battlefield) { e } else { entry.1 })).collect())
}

/// What the effect `c` could make of an entry, judged already (`Cx::entering`), with nothing asked and nothing done: one outcome,
/// or one for each choice it has (riot's). `None` where that can't be told without doing it: an effect with more to do to the
/// game, or an "as this enters" of its own that could decide what it is.
fn outcomes(cx: &mut Cx, (z, e): &Entry, c: Candidate) -> Option<Vec<Entry>> {
    let mut entry = *e;
    let before = Proposal::ZoneChange(*z);
    let mut after = before;
    let mut optional = false;
    match c.origin {
        Origin::Intrinsic => {
            let would = cx.entering.as_ref()?;
            let counts = crate::ops::intrinsic_counters(cx, &would.entering, Some(&would.chars));
            crate::ops::add_counters(&mut entry, &counts);
        }
        Origin::Printed | Origin::Given(_) => {
            let def = static_replacement(cx, c);
            if def.then.is_some() {
                return None;
            }
            optional = def.optional.is_some();
            let controller = static_controller(cx, c, &before);
            let asker = static_asker(cx, c, controller)?;
            let _text = static_text(cx, c);
            def.reshape(cx, &asker, &mut after);
        }
        Origin::Granted(timestamp) => {
            let (effect, def) = granted(cx, timestamp)?;
            if def.then.is_some() {
                return None;
            }
            optional = def.optional.is_some();
            let asker = granted_asker(cx, c.source, effect)?;
            (def.apply)(&WithWords::effect(cx, effect), &asker, effect.affected, &mut after);
        }
        Origin::CountersIf => {
            let (counters, words) = entry.counters_if.take()?;
            crate::ops::add_counters(&mut entry, &counters.counters(&cx.entering.as_ref()?.chars, words));
        }
        Origin::EntersWith(ability) => {
            let under = Entering { controller: z.controller, tapped: z.tapped, ..entry };
            let (_, _, counter, count) = crate::ops::enters_with(cx, &cx.entering.as_ref()?.chars, &under, |a, i| (a, i) != (ability, c.index)).pop()?;
            crate::ops::apply_enters_with(&mut entry, counter, count);
        }
        Origin::Riot => {
            let mut counter = entry;
            counter.counters[CounterKind::PlusOne as usize] += 1;
            entry.keywords = entry.keywords.with(Keyword::Haste);
            return Some(vec![(*z, counter), (*z, entry)]);
        }
        Origin::PlayedTapped => return Some(vec![(ZoneChange { tapped: true, ..*z }, entry)]),
        // Its own changes only how it enters (Tibalt's emblem, a battle's "enters tapped"), the same whatever counters it has, so
        // it is left as still the same entry.
        Origin::Enters(_) if !own_decides_what_it_is(cx, (z, e)) => entry.own = None,
        _ => return None,
    }
    drop_replaced_arrival(&before, &mut after);
    let Proposal::ZoneChange(after) = after else { unreachable!("an effect cannot change the kind of the event") };
    Some(if optional { vec![(after, entry), (*z, entry)] } else { vec![(after, entry)] })
}

/// Whether the entering permanent's own "as this enters" could decide whether it is a planeswalker, a battle or a Saga there with
/// its abilities: one of its own static abilities changes such things, and may read what it chose, or what it would be depends on
/// whether it is tapped or on the counters on it. One that exchanges its text box may get any such ability.
fn own_decides_what_it_is(cx: &mut Cx, (z, e): (&ZoneChange, &Entering)) -> bool {
    if crate::ops::entering_texts(cx, e).any(|(text, _)| crate::layers::changes_kind(cx.card(text))) || crate::ops::may_exchange_text(cx, e) {
        return true;
    }
    if !crate::ops::may_differ_there(cx, e) {
        return false;
    }
    let mut counts = |tapped: bool, more: i32| {
        let mut entering = Entering { controller: z.controller, tapped, subtypes: z.subtypes, also_becomes: z.becomes, ..*e };
        crate::ops::add_counters(&mut entering, &z.counters.map(|n| n + more));
        let would = crate::ops::as_it_would_exist(cx, &entering);
        crate::ops::intrinsic_counters(cx, &entering, Some(&would.chars))
    };
    let as_is = counts(z.tapped, 0);
    [(!z.tapped, 0), (z.tapped, 1), (!z.tapped, 1)].into_iter().any(|(tapped, more)| counts(tapped, more) != as_is)
}

/// Asks the affected player which of several effects applies first (CR 616.1). When the question has no answer yet
/// the run is abandoned and replayed with it (see `Cx::ask_core`), so the first is taken to carry on to the end.
fn choose(cx: &mut Cx, proposal: &Proposal, found: &[Candidate]) -> Option<usize> {
    choose_among(cx, proposal, found, std::slice::from_ref(proposal), &|_, _, _| true)
}

/// `choose`, of effects judged on the event's `parts` (`identical_sets`): a set of identical effects is one choice, shown
/// once with how many it holds, and where every effect is in one set nothing is asked (RX-12).
fn choose_among(cx: &mut Cx, proposal: &Proposal, found: &[Candidate], parts: &[Proposal], alike: &dyn Fn(&Cx, Candidate, Candidate) -> bool) -> Option<usize> {
    // A concession at this question may remove its candidates (CR 104.3a, 611.3b); rebuild before asking.
    if cx.concessions_here() {
        return None;
    }
    let sets = identical_sets(cx, parts, found, alike);
    if let [(only, _)] = sets[..] {
        return Some(only);
    }
    let ask = RequestKind::ChooseReplacement {
        subject: subject_of(proposal),
        life: match proposal {
            Proposal::LifeChange(l) => Some(l.amount),
            _ => None,
        },
        sources: sets.iter().map(|&(i, _)| found[i].source).collect(),
        hints: sets.iter().map(|&(i, n)| {
            let c = &found[i];
            let hint = hint_of(cx, proposal, c);
            if let Origin::Granted(timestamp) = c.origin
                && let Some((effect, def)) = granted(cx, timestamp)
                && def.show_captured_value
            {
                return format!("{hint} (value: {})", effect.kind.replacement_value()).into();
            }
            if n > 1 {
                return format!("{hint} ({n} identical effects)").into();
            }
            hint.into()
        }).collect(),
        // The words each hint's text has (CR 612.1), for the hint to be shown in them: looked up only once a text-changing
        // effect has been made in the game (`GameState::text_changed`), and kept only where one reads other than printed.
        hint_words: if cx.s().text_changed {
            let words: Vec<Option<(CardId, Words)>> =
                sets.iter().map(|&(i, _)| hint_text(cx, &found[i]).filter(|(_, w)| !w.is_printed())).collect();
            if words.iter().any(Option::is_some) { words } else { Vec::new() }
        } else {
            Vec::new()
        },
        damage: match proposal {
            Proposal::Damage(d) => Some(DamageAbout { source: d.source, to: d.target, amount: d.amount }),
            _ => None,
        },
        turn: false,
        part: None,
        counters: match proposal {
            Proposal::Counters(c) => CounterKind::ALL.into_iter().zip(c.counts).filter(|&(_, n)| n > 0).collect(),
            _ => Vec::new(),
        },
        draw: matches!(proposal, Proposal::Draw(_)),
        mana: false,
    };
    let player = affected(cx, proposal);
    // Known to who chooses after them for the same event (CR 101.4b).
    let publishes = cx.publishes_choices().then(|| crate::Publishes {
        source: subject_of(proposal).unwrap_or(match proposal {
            Proposal::Damage(d) => d.source,
            _ => ObjectId::NONE,
        }),
        to: ChosenTo::ApplyFirst,
        shape: crate::Shape::Effects(effects_chosen(cx, proposal, sets.iter().map(|&(i, _)| found[i]))),
    });
    match cx.ask_publishing(player, ask, publishes) {
        Ok(Answer::Index(i)) if (i as usize) < sets.len() => Some(sets[i as usize].0),
        _ => Some(0),
    }
}

/// Whether `z` moves a card out of a hidden zone to somewhere other than the battlefield: it may still be unseen once it has
/// moved (a card discarded with Library of Leng), so nothing told of the event may say which card it is (CR 101.4a).
fn may_stay_hidden(cx: &Cx, z: &ZoneChange) -> bool {
    cx.s().obj(z.object).zone.kind().is_hidden() && !z.to.is(ZoneKind::Battlefield)
}

/// The effects `offered` for `proposal`, each as a player's choice of it is told. Of a card that may stay hidden, its own effect
/// (madness) is no part of what is told, nor that there was a choice where it is one of only two effects: a card without one would
/// have had none.
fn effects_chosen(cx: &Cx, proposal: &Proposal, offered: impl Iterator<Item = Candidate> + Clone) -> Vec<Option<(ChoiceMade, Option<u32>)>> {
    let hidden = match proposal {
        Proposal::ZoneChange(z) if may_stay_hidden(cx, z) => Some(z.object),
        _ => None,
    };
    let told = |c: &Candidate| hidden != Some(c.source);
    let chooses = hidden.is_none() || offered.clone().filter(told).count() > 1;
    offered.map(|c| (chooses && told(&c)).then(|| effect_chosen(cx, proposal, &c))).collect()
}

/// The effect `c` as a player's choice of it is told (`ChoiceMade::Effect`), and the number its hint names, if any.
fn effect_chosen(cx: &Cx, proposal: &Proposal, c: &Candidate) -> (ChoiceMade, Option<u32>) {
    let (card, words) = hint_text(cx, c).unwrap_or((CardId(0), Words::NONE));
    let value = match c.origin {
        Origin::Granted(timestamp) => granted(cx, timestamp).filter(|(_, def)| def.show_captured_value).map(|(effect, _)| effect.kind.replacement_value()),
        _ => None,
    };
    (ChoiceMade::Effect { of: c.source, hint: hint_of(cx, proposal, c), card, words: words.key() }, value)
}

/// Whether `you` take an optional effect ("you may ... instead", CR 614.1a) as it would apply: the effect's "you", the
/// controller of its source (CR 109.5) - or for one functioning from a graveyard, its owner - who need not be the affected
/// player who orders the effects (CR 616.1): "if a creature an opponent controls would die, you may exile it instead" is the
/// effect's controller's choice. When the question has no answer yet the run goes on as if they did and is replayed with the
/// answer (see `Cx::ask_core`).
/// A replacement of damage says which damage it is about (`Purpose::AskDamage`): a player asked once for each of several
/// creatures is told which one each question is for; a replacement of a move says which object it would move
/// (`Purpose::AskMove`), as each card of one discard is asked about on its own.
fn takes(cx: &mut Cx, you: PlayerId, source: ObjectId, question: &'static Question, about: Option<&Proposal>) -> bool {
    let purpose = match about {
        Some(Proposal::Damage(d)) => Purpose::AskDamage(question, DamageAbout { source: d.source, to: d.target, amount: d.amount }),
        Some(Proposal::ZoneChange(z)) => Purpose::AskMove(question, z.object),
        _ => Purpose::Ask(question),
    };
    let ask = RequestKind::May { source, purpose };
    // An effect of something everyone sees, asked of whatever card it is (Library of Leng), says nothing of which card that is:
    // what is chosen is known, the card is not (CR 101.4a-b). A hidden card's own effect (a commander's) would say it.
    let publishes = match about {
        Some(Proposal::ZoneChange(z)) if may_stay_hidden(cx, z) => {
            (cx.publishes_choices() && !cx.s().obj(source).zone.kind().is_hidden())
                .then_some(crate::Publishes { source, to: ChosenTo::Choose, shape: crate::Shape::May(Target::Object(z.object)) })
        }
        _ if cx.publishes_choices() => crate::publishes(cx.s(), &ask),
        _ => None,
    };
    !matches!(cx.ask_publishing(you, ask, publishes), Ok(Answer::No))
}

/// Runs what an effect does to the game besides reshaping the event (`ReplacementThen`): the modified event, every part of
/// which meets only the effects that have not yet had their opportunity at the event (CR 614.5), `applied`. What it does, the
/// effect's controller does (CR 609.1): the counters it puts are theirs (`Cx::doer`).
fn run_then<T>(cx: &mut Cx, applied: &[Applied], source: ObjectId, controller: PlayerId, then: impl FnOnce(&mut Cx) -> T) -> T {
    let outer = std::mem::replace(&mut cx.lineage, applied.to_vec());
    let result = callback_instructions(cx, source, |cx| cx.acting_as(controller, then));
    cx.lineage = outer;
    result
}

/// A replacement's additional instructions are its own card code (CR 614.6),
/// not extra instructions of the spell whose event is being changed. Check that
/// code at its own resolution depth: grouping a core event must not silently
/// permit arbitrary unannounced changes inside its callbacks. Carry pending
/// changes into it so an event or explicit sentence boundary judges the whole
/// game, then restore the enclosing core instruction's bookkeeping.
fn callback_instructions<T>(cx: &mut Cx, source: ObjectId, callback: impl FnOnce(&mut Cx) -> T) -> T {
    let outer = cx.g.check;
    cx.g.check = crate::StateCheck { depth: 1, resolving: Some(source), due: outer.due, open: false, done: outer.done, judged: false, replacement_callback: true, unsettled: false };
    // Its instructions make continuous effects of their own, never parts of the one the event's instruction is making (CR
    // 613.6, `Game::effect_scope`).
    let outer_effect = cx.g.effect_scope.take();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| callback(cx)));
    cx.g.effect_scope = outer_effect;
    let checked = std::mem::replace(&mut cx.g.check, outer);
    let result = result.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
    // A callback may judge the caller's pending change, then make another. Its
    // final `due` alone cannot tell whether that earlier change was judged.
    if checked.judged { cx.state_judged(); }
    if checked.due {
        cx.g.check.due = true;
        if checked.open || checked.done { cx.g.check.open = true; }
    }
    result
}

/// The counters a replacement effect gives a card arriving in a zone other than the battlefield (the void counter of
/// Dauthi Voidwalker) are put by the effect's controller (CR 609.1); those a permanent enters with stay its controller's
/// unless the effect names another (CR 122.6a).
fn note_counters_by(before: &Proposal, after: &mut Proposal, controller: PlayerId) {
    if let (Proposal::ZoneChange(b), Proposal::ZoneChange(a)) = (before, after)
        && a.counters != b.counters
        && !a.to.is(ZoneKind::Battlefield)
    {
        a.counters_by = controller;
    }
}

/// Redirecting a move onto the battlefield is that replacement's instruction (CR 609.1, 614.1a), unless it names
/// another player explicitly. Merely changing an entering permanent's controller does not change its putter.
fn note_put_by(before: &Proposal, after: &mut Proposal, controller: PlayerId) {
    if let (Proposal::ZoneChange(before), Proposal::ZoneChange(after)) = (before, after) {
        if !after.to.is(ZoneKind::Battlefield) {
            after.put_by = None;
        } else if !before.to.is(ZoneKind::Battlefield) && after.put_by.is_none() {
            after.put_by = Some(controller);
        }
    }
}

/// CR 614.9: an invalid redirection does nothing; it does not replace valid damage with no damage. Nor does one of damage
/// a static ability or a resolved rule says can't be dealt instead to another permanent or player
/// (`static_rules::damage_cant_be_redirected`).
/// Replacement functions are pure, so an invalid effect is neither offered nor consumed nor followed by its `then`.
fn valid_redirection(cx: &Cx, before: &Proposal, apply: impl FnOnce(&mut Proposal)) -> bool {
    let Proposal::Damage(original) = before else { return true };
    let mut after = *before;
    apply(&mut after);
    let Proposal::Damage(changed) = after else { unreachable!("a replacement cannot change the event kind") };
    original.target == changed.target || redirectable(cx, original) && damage_recipient(cx, changed.target)
}

/// Partial redirection obeys the same recipient authority as whole redirection
/// (CR 614.9). An impossible redirection neither reduces the original damage nor
/// consumes its once-only effect.
fn valid_damage_components(cx: &Cx, before: &Proposal, components: &[DamageComponent]) -> bool {
    let Proposal::Damage(original) = before else { return components.is_empty() };
    components.iter().all(|c| match *c {
        DamageComponent::Redirected { target, amount } if amount > 0 => redirectable(cx, original) && damage_recipient(cx, target),
        _ => true,
    })
}

/// Whether the damage may be dealt to another recipient than the one it would be dealt to now: that one is still a
/// recipient of damage (CR 614.9), and no static ability or resolved rule says the damage can't be dealt instead to another
/// permanent or player.
fn redirectable(cx: &Cx, d: &DamageEvent) -> bool {
    damage_recipient(cx, d.target) && !crate::static_rules::damage_cant_be_redirected(cx, d.source, d.target, d.combat)
}

/// Whether damage can be dealt to `target`: a player in the game, or a battle, creature or planeswalker on the battlefield (CR
/// 120.1, 120.1a).
pub(crate) fn damage_recipient(q: &dyn Query, target: Target) -> bool {
    match target {
        Target::Player(p) => q.state().players.get(p.index()).is_some_and(|p| !p.lost),
        Target::Object(id) if id.index() < q.state().objects.len() && live(q.state(), id) && q.is_on_battlefield(id) => {
            let chars = q.chars(id);
            chars.is(CardType::Creature) || chars.is(CardType::Planeswalker) || chars.is(CardType::Battle)
        }
        _ => false,
    }
}

/// Applies the effects to the proposal, one at a time: each is judged again after the one before it has changed the
/// event (CR 616.1f), and none applies twice (CR 614.5), nor to an event that is part of what one of them made of an event
/// it applied to already (`Cx::lineage`).
fn apply(cx: &mut Cx, proposal: &mut Proposal) {
    apply_to(cx, proposal, None);
}

/// `apply`, to a permanent's entry with its own replacements still to apply (`Entering::own`) where `entry` is given.
/// Each effect is its own text, its source's now, though a resolving ability's instructions made the event (`Cx::own_text`).
fn apply_to(cx: &mut Cx, proposal: &mut Proposal, entry: Option<&mut Entering>) {
    apply_to_observed(cx, proposal, entry, None, None);
}

/// An optional receipt of actual applications, not value comparisons: replacing an instruction with the same count
/// still replaces it (CR 121.6c), while declining an optional replacement leaves the instruction's own draws intact.
fn apply_to_observed(cx: &mut Cx, proposal: &mut Proposal, entry: Option<&mut Entering>, enters_as: Option<&Entering>, observed: Option<&mut bool>) {
    let _ = apply_while(cx, proposal, entry, enters_as, observed);
}

/// `apply_to_observed`; the effects applied, where one had what was to go elsewhere enter the battlefield (`begins_an_entry`) and
/// those that modify its entry are still to apply.
fn apply_while(cx: &mut Cx, proposal: &mut Proposal, entry: Option<&mut Entering>, enters_as: Option<&Entering>, observed: Option<&mut bool>) -> Option<Vec<Applied>> {
    // Damage is formed with its whole event (`damage_event_inner`); what an effect adds to damage reaches here never.
    let progress = cx.instruction(|cx| cx.own_text(false, |cx| apply_each(cx, proposal, entry, enters_as, false, None, &mut [None; 8], observed)), |_| true);
    progress.map(|DamageProgress::Expanded { applied, .. }| applied)
}

enum DamageProgress {
    Expanded { added: Vec<DamageComponent>, applied: Vec<Applied> },
}

/// Whether the event can still happen once a player has left the game as it was being replaced (CR 104.3a): not one that would
/// happen to them (CR 800.4a). A permanent about to become tapped or to assign combat damage is now who controls it's, who
/// chooses what applies (CR 616.1); what else is of an object is judged as its event is (`Cx::one_event`).
fn still_happens(cx: &Cx, proposal: &mut Proposal) -> bool {
    match proposal {
        Proposal::Tap(Tap { permanent, controller })
        | Proposal::LoyaltyLoss(LoyaltyLoss { permanent, controller, .. })
        | Proposal::CombatDamageAssignment(CombatDamageAssignment { creature: permanent, controller }) => {
            *controller = cx.s().obj(*permanent).controller;
            true
        }
        Proposal::LifeChange(_) | Proposal::DrawInstruction(_) | Proposal::Draw(_) | Proposal::Mill(_) | Proposal::Scry(_) | Proposal::Learn(_) | Proposal::SpellCopies(_) | Proposal::Proliferate(_) | Proposal::GameLoss(_)
        | Proposal::PlayerCounters(_) | Proposal::TokenCreation(_) | Proposal::ManaProduction(_) => cx.s().in_game(affected(cx, proposal)),
        _ => true,
    }
}

/// `entry` is the entry whose own replacements are among the effects (`Entering::own`); `enters_as`, how a permanent was about to
/// enter whose own have applied or are none (`zone_change_of`), only what it is judged on.
#[allow(clippy::too_many_arguments)]
fn apply_each(cx: &mut Cx, proposal: &mut Proposal, mut entry: Option<&mut Entering>, enters_as: Option<&Entering>, group_once: bool, mut selected: Option<Candidate>, commander_declined_to: &mut [Option<Zone>; 8], mut observed: Option<&mut bool>) -> Option<DamageProgress> {
    let mut applied: Vec<Applied> = cx.lineage.clone();
    loop {
        if let Proposal::ZoneChange(z) = proposal && !z.to.is(ZoneKind::Battlefield) {
            z.put_by = None;
        }
        // A card's replacement can ask to regenerate directly (701.19b), as
        // Clergy of the Holy Nimbus does. "Can't" also defeats that request.
        // Clear it before looking for further replacements, so a shield counter
        // can still replace destruction and the event remains a destruction.
        if let Proposal::ZoneChange(z) = proposal {
            if z.regenerated && (!z.destroy || crate::static_rules::cant_be_regenerated(cx, cx.cards(), z.object)) {
                z.regenerated = false;
                z.regeneration_shield = false;
            }
        }
        // An entering permanent is judged as it would exist with the changes of the replacements applied so far (CR 614.12).
        if let Proposal::ZoneChange(z) = *proposal {
            crate::ops::rejudge_entering(cx, &z, enters_as);
        }
        // An entry a static ability keeps from happening, judged on the permanent as the replacements applied so far left it
        // (CR 614.17d), can't happen: no other replacement effect modifies or replaces it (CR 614.17c), and nothing moves.
        if let Proposal::ZoneChange(z) = proposal
            && z.to.is(ZoneKind::Battlefield)
            && crate::ops::judged_entry_forbidden(cx, z.object)
        {
            z.replaced = true;
            return None;
        }
        if let Proposal::Counters(placement) = proposal {
            // A non-entering recipient's controller is live information, not the controller from when its first
            // replacement choice was built (CR 616.1, 611.3a). A concession, or what a question before it had paid, can change it here.
            // An entry instead keeps its prospective controller, even while its object is still in another zone
            // (CR 614.12). Neither case changes the damage/effect's putter.
            if !placement.entering {
                if !live(cx.s(), placement.object) || !cx.s().obj(placement.object).zone.is(ZoneKind::Battlefield) {
                    placement.counts = [0; CounterKind::COUNT];
                    return None;
                }
                placement.controller = cx.s().obj(placement.object).controller;
            }
            placement.counts = without_banned(cx, placement.object, placement.controller, placement.counts);
            if placement.counts.iter().all(|&n| n <= 0) {
                return None;
            }
        }
        let mut found = match selected.take() {
            // The effect chosen for the part it is still eligible for applies only if it still applies to it as that part
            // is now; otherwise it does nothing to it.
            Some(candidate) if candidates(cx, proposal, &applied, entry.as_deref(), *commander_declined_to).contains(&candidate) => vec![candidate],
            Some(_) => return None,
            None => candidates(cx, proposal, &applied, entry.as_deref(), *commander_declined_to),
        };
        // A planeswalker's loyalty, a battle's defense, a Saga's lore counter: nobody is asked where they come among the others
        // where that changes nothing, and they wait for those that remain (CR 616.1).
        if found.len() > 1
            && let Some(at) = found.iter().position(|c| c.origin == Origin::Intrinsic)
            && let (Some(e), Proposal::ZoneChange(z)) = (entry.as_deref(), *proposal)
        {
            let intrinsic = found.remove(at);
            if intrinsic_order_matters(cx, (z, *e), &applied, intrinsic, &found, commander_declined_to) {
                found.insert(at, intrinsic);
            }
        }
        if found.is_empty() {
            return None;
        }
        // Several "enters with ... counters" abilities alone each add their own, in any order the same (CR 702.54c): not asked either.
        let pick = if found.len() > 1 && !found.iter().all(|c| prevents_all(cx, c)) && !found.iter().all(|c| matches!(c.origin, Origin::EntersWith(_))) {
            let Some(pick) = choose(cx, proposal, &found) else {
                if still_happens(cx, proposal) { continue } else { return None }
            };
            pick
        } else { 0 };
        let chosen = found[pick];
        if candidate_optional(cx, chosen)
            && cx.concessions_here()
        {
            // Re-enter the loop to refresh both the proposal and its candidates, even if the old candidate would
            // still match the stale proposal (for example, counters on a creature that just changed controller).
            if still_happens(cx, proposal) { continue } else { return None }
        }
        let Candidate { source, index, origin } = chosen;
        applied.push((source, index, origin));
        let start = *proposal;
        let mut added = Vec::new();
        match origin {
            Origin::Printed | Origin::Given(_) => {
                // Declined, it has had its opportunity, and the event goes on as it was (CR 614.5, 616.1).
                if !static_taken(cx, chosen, proposal) {
                    if group_once { return Some(DamageProgress::Expanded { added, applied }); }
                    continue;
                }
                apply_static(cx, proposal, chosen, None, &applied, &mut added);
            }
            Origin::Granted(timestamp) => {
                let Some((&e, def)) = granted(cx, timestamp) else { continue };
                if def.optional.is_some_and(|q| !takes(cx, e.controller, source, q, Some(&*proposal))) {
                    if group_once { return Some(DamageProgress::Expanded { added, applied }); }
                    continue;
                }
                apply_granted(cx, proposal, source, e, def, &applied, true, &mut added);
            }
            // "That player discards it, but exiles it instead of putting it into their graveyard" (CR 702.35a): the
            // graveyard is its owner's (CR 400.3), and so is the exile it goes to.
            Origin::Madness => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.to = Zone::exile(z.to.player);
                    z.madness = madness_of(cx, source, index);
                }
            }
            Origin::Commander => {
                // Its owner's to say, who is in the game: one who leaves at this very question leaves before the event and takes it
                // with them (`Cx::one_event`, CR 800.4a).
                if matches!(cx.ask_rule(cx.s().obj(source).owner, RequestKind::May { source, purpose: Purpose::Optional }), Ok(Some(Answer::No))) {
                    commander_declined_to[index as usize] = match *proposal { Proposal::ZoneChange(z) => Some(z.to), _ => None };
                } else if let Proposal::ZoneChange(z) = proposal {
                    if let Some((identity, top)) = commander_components(cx, source).get(index as usize).copied() {
                        if top {
                            z.to = Zone::COMMAND;
                        } else if let Some(slot) = z.commander_components.iter_mut().find(|slot| **slot == ObjectId::NONE) {
                            *slot = identity;
                        }
                    }
                }
            }
            // Its own (CR 614.1c-d), to the entry as it now is: whether it enters tapped, and under whom, are the event's;
            // the rest it changes is the entry's. It is judged again as it would exist with it applied (CR 614.12), or, sent
            // elsewhere instead, is no entry at all.
            Origin::Enters(_) => {
                if let (Some(e), Proposal::ZoneChange(z)) = (entry.as_deref_mut(), &mut *proposal) {
                    crate::ops::apply_own_entering(cx, e, z.controller, z.tapped, index == 1);
                    z.controller = e.controller;
                    z.tapped = e.tapped;
                    if let Some(instead) = e.instead {
                        *z = sent_instead(cx, *z, instead);
                        cx.entering = None;
                    } else {
                        cx.entering = Some(crate::ops::as_it_would_exist(cx, e));
                    }
                }
            }
            // An instance of riot (CR 702.136a), its choice made by the player it now enters under (CR 614.12a): the counter
            // or the haste is the entry's. It is judged again as it would exist with it applied (CR 614.12).
            Origin::Riot => {
                if let (Some(e), Proposal::ZoneChange(z)) = (entry.as_deref_mut(), &mut *proposal) {
                    e.controller = z.controller;
                    e.tapped = z.tapped;
                    crate::ops::apply_riot(cx, e);
                    cx.entering = Some(crate::ops::as_it_would_exist(cx, e));
                }
            }
            // One of its "enters with ... counters" abilities (CR 614.1c, 702.54a), under the player it now enters under. It is
            // judged again as it would exist with them (CR 614.12).
            Origin::EntersWith(ability) => {
                if let (Some(e), Proposal::ZoneChange(z)) = (entry.as_deref_mut(), &mut *proposal)
                    && let Some(w) = cx.entering.as_ref().filter(|w| w.object == e.object)
                {
                    e.controller = z.controller;
                    e.tapped = z.tapped;
                    let gives = crate::ops::enters_with(cx, &w.chars, e, |a, i| (a, i) != (ability, chosen.index)).pop();
                    if let Some((_, _, counter, count)) = gives {
                        crate::ops::apply_enters_with(e, counter, count);
                    }
                    cx.entering = Some(crate::ops::as_it_would_exist(cx, e));
                }
            }
            // The counters the effect putting it there gives it for what it now would be (CR 614.1c, 614.12), each kind it
            // names, more it enters with (CR 122.6). Applied once: it is emptied. It is judged again as it would exist with
            // them (CR 614.12).
            Origin::CountersIf => {
                if let (Some(e), Proposal::ZoneChange(z)) = (entry.as_deref_mut(), &mut *proposal)
                    && let Some((counters, words)) = e.counters_if.take()
                    && let Some(w) = cx.entering.as_ref().filter(|w| w.object == e.object)
                {
                    e.controller = z.controller;
                    e.tapped = z.tapped;
                    for (n, with) in e.counters.iter_mut().zip(counters.counters(&w.chars, words)) {
                        *n += with;
                    }
                    cx.entering = Some(crate::ops::as_it_would_exist(cx, e));
                }
            }
            // Its loyalty, defense or lore counters (CR 306.5b, 310.4b, 715.3a), of what it now would be, more it enters with (CR
            // 122.6). It is judged again as it would exist with them (CR 614.12): Kaito, on his controller's turn, is a creature
            // from then on, which "other creatures you control enter with ..." applies to (CR 616.1f).
            Origin::Intrinsic => {
                if let (Some(e), Proposal::ZoneChange(z)) = (entry.as_deref_mut(), &mut *proposal)
                    && let Some(w) = cx.entering.as_ref().filter(|w| w.object == e.object)
                {
                    e.controller = z.controller;
                    e.tapped = z.tapped;
                    let counts = crate::ops::intrinsic_counters(cx, &w.entering, Some(&w.chars));
                    crate::ops::add_counters(e, &counts);
                    cx.entering = Some(crate::ops::as_it_would_exist(cx, e));
                }
            }
            // CR 614.1a, 401.4: put on the bottom of its owner's library instead, where a spell's own rider says so.
            Origin::ExileInstead if matches!(ExileInsteads::ALL.get(index as usize), Some(ExileInstead::BottomOfLibrary)) => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.to = Zone::library(cx.s().obj(z.object).owner);
                    z.bottom = true;
                }
            }
            // CR 701.6a, 614.1a: put where the spell countering it says, its owner's (CR 400.3) - a library's top or bottom
            // (CR 401.4).
            Origin::CounteredTo => {
                if let Proposal::ZoneChange(z) = proposal
                    && let Some(to) = z.countered_to
                {
                    let owner = cx.s().obj(z.object).owner;
                    let to = match to {
                        CounteredTo::Zone(to) => to,
                        // What else would change its entry is worked out for the permanent it enters as
                        // (`ops::countered_onto_battlefield`, CR 614.12).
                        CounteredTo::Battlefield(player) => {
                            z.to = Zone::BATTLEFIELD;
                            z.controller = player;
                            return None;
                        }
                    };
                    z.to = match to {
                        CounterTo::Hand => Zone::hand(owner),
                        CounterTo::LibraryTop | CounterTo::LibraryBottom => Zone::library(owner),
                        CounterTo::Exile => Zone::exile(owner),
                    };
                    z.bottom = to == CounterTo::LibraryBottom;
                }
            }
            // CR 718.6, 718.6a: into its owner's junkyard, a pile without an order in the command zone.
            Origin::Astrotorium => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.to = Zone::COMMAND;
                    z.bottom = false;
                    z.shuffle = false;
                }
            }
            // CR 702.34a, 614.1a: exiled instead, in its owner's exile (CR 400.3).
            Origin::Flashback | Origin::ExileInstead | Origin::Unearth | Origin::Finality => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.to = Zone::exile(cx.s().obj(z.object).owner);
                    // The dream counter goes on as the card arrives (CR 122.2: counters do not survive a zone change), put by the
                    // spell's controller whose ability had it exiled (CR 609.1).
                    let instead = if matches!(origin, Origin::ExileInstead) { ExileInsteads::ALL.get(index as usize).copied() } else { None };
                    if instead == Some(ExileInstead::Dream) {
                        z.counters[CounterKind::Dream as usize] += 1;
                        z.counters_by = cx.s().obj(z.object).controller;
                    }
                    // "If you do, it becomes plotted" (Lilah): only if this exile is the one that applied (CR 616.1).
                    if instead == Some(ExileInstead::Plot) {
                        z.plotted = true;
                    }
                }
            }
            // CR 716.3d: its controller exiles it, in its owner's exile, and may play the card from there.
            Origin::Adventure => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.to = Zone::exile(cx.s().obj(z.object).owner);
                    z.on_adventure = true;
                }
            }
            // CR 721.3d: shuffled into its owner's library.
            Origin::Omen => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.to = Zone::library(cx.s().obj(z.object).owner);
                    z.shuffle = true;
                }
            }
            // CR 702.88a: exiled, and cast again at its controller's next upkeep.
            Origin::Rebound => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.to = Zone::exile(cx.s().obj(z.object).owner);
                    z.rebounding = true;
                }
            }
            // CR 701.19a: the destruction never happens; the permanent is regenerated instead (`ops::move_together`).
            Origin::Regeneration => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.regenerated = true;
                    z.regeneration_shield = true;
                }
            }
            // CR 122.1c: the destruction never happens (CR 614.6); a shield counter is removed from the permanent instead
            // (`ops::move_together`). Or the damage to it is prevented, if it can be (CR 615.12), and a shield counter is
            // removed from it - once for the simultaneous damage event, however many sources deal it damage (CR 120.4).
            Origin::ShieldCounter => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.shielded = true;
                } else if let Proposal::Damage(d) = proposal {
                    if damage_can_be_prevented(cx, d) {
                        prevent(cx, d, d.amount, (source, index, origin));
                    }
                    if d.shielded != Some(source) {
                        d.shielded = Some(source);
                        after_the_event(cx, Afterward::CountersRemoved { object: source, kind: CounterKind::Shield, n: 1 });
                    }
                }
            }
            // CR 122.1d: it doesn't untap; a stun counter is removed from it instead, as the core carries out the event.
            Origin::Stun => {
                if let Proposal::Untap(u) = proposal {
                    u.untaps = false;
                    u.remove[CounterKind::Stun as usize] += 1;
                }
            }
            // CR 614.1d: it enters tapped.
            Origin::PlayedTapped => {
                if let Proposal::ZoneChange(z) = proposal {
                    z.tapped = true;
                }
            }
            // CR 702.16e, 615.1: the damage is prevented, all of it.
            Origin::Protection(_) => {
                if let Proposal::Damage(d) = proposal {
                    prevent(cx, d, d.amount, (source, index, origin));
                }
            }
            // CR 615.1: a static ability's prevention, of all the damage or of as much as it says, of the damage as it now is
            // (CR 616.1f); none of damage that can't be prevented (CR 615.12). What it does besides is done once the damage has
            // been dealt, whether or not it prevented any (CR 615.5, 615.12).
            Origin::Prevention | Origin::GivenPrevention(_) => {
                // One its source no longer has does nothing.
                let you = controller_of(cx, source, proposal);
                let held = match origin {
                    Origin::GivenPrevention(instance) => given_prevention_held(cx, source, instance).map(|given| (given.def, given.asker(source, you), given.held.words)),
                    _ => printed_preventions(cx, source).nth(index as usize).map(|printed| (printed.def, printed.asker(cx, source, you, RuleList::Preventions), None)),
                };
                if let Some((def, asker, words)) = held {
                    if let PreventionAmount::CounterForEach(kind) = def.amount
                        && let Proposal::Damage(d) = proposal
                    {
                        let n = counters_left(cx, source, kind).min(d.amount);
                        if damage_can_be_prevented(cx, d) {
                            prevent(cx, d, n, (source, index, origin));
                        }
                        after_the_event(cx, Afterward::CountersRemoved { object: source, kind, n });
                    } else if let Proposal::Damage(d) = proposal
                        && damage_can_be_prevented(cx, d)
                    {
                        // Asked in the words of the text that gave it, where it was given (CR 612.3).
                        let asked = |cx: &Cx, how_much: fn(&dyn Query, &Asker, &DamageEvent) -> u32| {
                            let _text = words.map(|words| cx.ability_text(source, || words));
                            how_much(cx, &asker, d)
                        };
                        let amount = match def.amount {
                            PreventionAmount::All | PreventionAmount::AllOfEachSource | PreventionAmount::CounterForEach(_) => d.amount,
                            PreventionAmount::Relative(how_much) => asked(cx, how_much),
                            PreventionAmount::Specific(how_much) => allowance_left(cx, (source, index, origin), d, |cx| asked(cx, how_much)),
                        };
                        prevent(cx, d, amount, (source, index, origin));
                    }
                    if let Some(then) = def.then {
                        let parts = vec![Replaced { before: start, after: *proposal }];
                        after_the_event(cx, Afterward::Printed { then, key: (source, index, origin), asker, words, parts, applied: applied.clone() });
                    }
                }
            }
            // CR 702.64a-b: the instance prevents N of what the source deals the creature at one time.
            Origin::Absorb => {
                let absorb = absorbs(cx, source).nth(index as usize);
                if let (Some(absorb), Proposal::Damage(d)) = (absorb, &mut *proposal)
                    && damage_can_be_prevented(cx, d)
                {
                    let amount = allowance_left(cx, (source, index, origin), d, |_| absorb.n);
                    prevent(cx, d, amount, (source, index, origin));
                }
            }
            Origin::GrantedPrevention(timestamp) => {
                if let Proposal::Damage(d) = proposal {
                    let e = *cx.s().effects.iter().find(|e| e.timestamp == timestamp).expect("the effect that applies");
                    let EffectKind::Prevention { card, index, shield, .. } = e.kind else { unreachable!("a prevention effect") };
                    let of_it = part_covered(cx, &e, d);
                    let prevented = match shield {
                        Shield::All | Shield::NextTime => of_it,
                        // What its controller chose for this recipient, where it is divided among several (`DividedShields`).
                        Shield::Next(left) => {
                            let share = cx.damage.as_mut().and_then(|c| c.share.take());
                            left.min(of_it).min(share.unwrap_or(left))
                        }
                    };
                    let part = Prevented { source: d.source, target: d.target, amount: prevented, combat: d.combat };
                    // Of damage that can't be prevented the effect prevents none and no shield is reduced; it applies for the
                    // rest of what it does alone (CR 615.12, `PreventionThen::Regardless`).
                    if damage_can_be_prevented(cx, d) {
                        prevent(cx, d, prevented, (source, 0, origin));
                        match shield {
                            // CR 615.8: "the next time" prevents all of the one event, and is used up once the event has been
                            // dealt (`Afterward::Prevented`): the event's other parts it applies to are prevented too.
                            Shield::All | Shield::NextTime => {}
                            // CR 615.7: each 1 damage prevented reduces the shield by 1; once it is 0 the rest is dealt, and
                            // the effect is used up.
                            Shield::Next(_) => spend(cx, timestamp, prevented),
                        }
                    }
                    // CR 615.5: the rest of the effect, once the event has been dealt; the use of a "next time" (CR 615.8); and
                    // the life it gains as part of the event (CR 120.4, `prevention_gains`).
                    let def = &cx.cards().get(card).granted_preventions[index as usize];
                    if prevented > 0 && (def.then.is_some() || def.gain_prevented || shield == Shield::NextTime) {
                        after_the_event(cx, Afterward::Prevented { effect: e, parts: vec![part] });
                    }
                }
            }
        }
        if let Some(applied) = observed.as_deref_mut() {
            *applied = true;
        }
        if is_prevention(origin)
            && let (Proposal::Damage(before), Proposal::Damage(after)) = (start, *proposal)
        {
            let spent = if specific(cx, (source, index, origin)) { before.amount - after.amount.min(before.amount) } else { 0 };
            if spent > 0 && let Some(context) = cx.damage.as_mut() { context.applied((source, index, origin), DamageScope::of(&before), spent); }
        }
        drop_replaced_arrival(&start, proposal);
        note_sent_by(&start, proposal, source);
        if let Proposal::ZoneChange(z) = &mut *proposal {
            for declined in commander_declined_to.iter_mut() {
                if *declined != Some(z.to) {
                    *declined = None;
                }
            }
        }
        if group_once || !added.is_empty() || (entry.is_none() && enters_as.is_none() && begins_an_entry(&start, proposal)) {
            return Some(DamageProgress::Expanded { added, applied });
        }
    }
}

/// Whether an effect just applied has an object enter the battlefield that was to go elsewhere (Obstinate Baloth, in place of its
/// discard). What applies to it next is what modifies how a permanent enters, which its entry has to be prepared for
/// (`ops::entry_in_place`).
fn begins_an_entry(before: &Proposal, after: &Proposal) -> bool {
    matches!((before, after), (Proposal::ZoneChange(b), Proposal::ZoneChange(a)) if !b.to.is(ZoneKind::Battlefield) && a.to.is(ZoneKind::Battlefield) && !a.replaced)
}

/// A single pending mixed life or zone-change occurrence. Each keeps its own replacement history and declined
/// commander destinations across choices (CR 614.5, 616.1f).
struct MixedOccurrence {
    proposal: Proposal,
    applied: Vec<Applied>,
    declined: [Option<Zone>; 8],
    selected: Option<Candidate>,
    /// For the card components of a merged token's move (CR 731.3e), the occurrence of the permanent's move it is judged with.
    dependency: Option<usize>,
    /// The card components have been moved by an effect for cards alone, and no longer go as the permanent does.
    cards_moved: bool,
    done: bool,
    /// An effect has it enter the battlefield instead: the rest is its entry's to apply (`begins_an_entry`).
    enters: bool,
}

/// The occurrence of the card components of the merged token whose move is at `at`, if it has cards among its components.
fn cards_of(pending: &[MixedOccurrence], at: usize) -> Option<usize> {
    pending.iter().position(|part| part.dependency == Some(at))
}

/// What applies to the occurrence at `at`, as the affected player chooses among it (CR 616.1): its own effects, and for a merged
/// token's move with cards among its components, those for cards alone that apply to them (CR 731.3e) - one choice over both,
/// since applying an effect to the permanent applies it to all its components (CR 731.3d) and can keep one for cards from
/// applying (CR 616.1f), as moving the cards by one leaves the permanent's own to apply to it. A move that doesn't happen
/// (regenerated, a shield counter, replaced by nothing) moves none of its components.
fn occurrence_candidates(cx: &Cx, pending: &[MixedOccurrence], at: usize) -> Vec<Candidate> {
    let part = &pending[at];
    let mut found = candidates(cx, &part.proposal, &part.applied, None, part.declined);
    if let Some(cards) = cards_of(pending, at)
        && !matches!(part.proposal, Proposal::ZoneChange(z) if z.regenerated || z.shielded || z.replaced)
    {
        let cards = &pending[cards];
        for c in candidates(cx, &cards.proposal, &cards.applied, None, cards.declined) {
            if !found.contains(&c) {
                found.push(c);
            }
        }
    }
    found
}

fn mixed_has_choice(cx: &Cx, proposal: &Proposal, found: &[Candidate]) -> bool {
    // A set of identical effects is one choice (RX-12): several of one alone are applied as one mandatory effect is.
    (found.len() > 1 && identical_sets(cx, std::slice::from_ref(proposal), found, &|_, _, _| true).len() > 1) || found.iter().any(|c| match c.origin {
        Origin::Printed | Origin::Given(_) => static_replacement(cx, *c).optional.is_some(),
        Origin::Commander => true,
        _ => false,
    }) || matches!(proposal, Proposal::Damage(_))
}

fn mixed_occurrence(cx: &Cx, proposal: Proposal, occurrence: usize) -> ReplacementOccurrence {
    match proposal {
        Proposal::LifeChange(l) => ReplacementOccurrence::Life { player: l.player, amount: l.amount, occurrence },
        Proposal::ZoneChange(z) => ReplacementOccurrence::Object { object: z.object, reason: z.reason, component: cx.s().obj(z.object).token && z.is_card, occurrence },
        _ => unreachable!("mixed resolution supports life and zone changes"),
    }
}

/// Prepare the replacements of simultaneous life and zone events together. Choose one replacement at a time and then
/// re-evaluate APNAP, so what it made of its occurrence, or a concession, can introduce an earlier player's next choice (CR 101.4d).
/// `applied` names, by its place, each one that is the doing of an effect on another event, with the effects that had their
/// opportunity at that one (CR 614.5, `Doing`). `entering` is given, by its place, each move an effect turned into an entry, with the
/// effects applied to it so far: what else modifies it is still to apply (`ops::entry_in_place`).
pub(crate) fn mixed_life_and_zone(cx: &mut Cx, proposals: &mut [Proposal], dependencies: &[(usize, usize)], applied: &[(usize, &[Applied])], entering: &mut Vec<(usize, Vec<Applied>)>) -> bool {
    schedule(cx, proposals, dependencies, applied, false, entering)
}

/// Prepare the life results of one damage event (CR 120.4c): the loss its damage causes a player (`LifeChange::damage`),
/// lifelink's gains and a prevention effect's gain, each its own occurrence. They are results of one event, so the
/// affected player chooses among every effect that would modify any of their results, one at a time (CR 616.1, 616.1f) -
/// even a single mandatory one on each of two results, since applying one can change whether the other applies - and
/// each result is judged with the others as they now stand (`LifeChange::alongside`). Whether any replacement was possible.
pub(crate) fn damage_life_results(cx: &mut Cx, proposals: &mut [Proposal]) -> bool {
    schedule(cx, proposals, &[], &[], true, &mut Vec::new())
}

/// Each pending life change of a damage event sees the net of its player's other results (`LifeChange::alongside`).
fn see_alongside(pending: &mut [MixedOccurrence]) {
    for at in 0..pending.len() {
        let Proposal::LifeChange(l) = pending[at].proposal else { continue };
        let alongside = pending.iter().enumerate()
            .filter(|&(other, _)| other != at)
            .filter_map(|(_, o)| match o.proposal {
                Proposal::LifeChange(o) if o.player == l.player => Some(i64::from(o.amount)),
                _ => None,
            })
            .sum();
        if let Proposal::LifeChange(l) = &mut pending[at].proposal {
            l.alongside = alongside;
        }
    }
}

fn schedule(cx: &mut Cx, proposals: &mut [Proposal], dependencies: &[(usize, usize)], applied: &[(usize, &[Applied])], one_event: bool, entering: &mut Vec<(usize, Vec<Applied>)>) -> bool {
    // In the common case with no applicable replacement machinery, avoid building or scanning pending lineages.
    if !proposals.iter().any(|p| match p {
        Proposal::ZoneChange(z) => zone_change_possible(cx, z),
        Proposal::LifeChange(_) => possible(cx, None),
        _ => false,
    }) { return false; }
    let outer_entering = cx.entering.clone();
    let mut pending: Vec<_> = proposals.iter().copied().enumerate().map(|(at, proposal)| MixedOccurrence {
        proposal, declined: [None; 8], selected: None,
        applied: applied.iter().find(|&&(its, _)| its == at).map_or_else(|| cx.lineage.clone(), |(_, applied)| applied.to_vec()),
        dependency: dependencies.iter().find_map(|&(child, parent)| (child == at).then_some(parent)), cards_moved: false, done: false, enters: false,
    }).collect();
    loop {
        // A concession may remove a recipient or change who controls a pending permanent.
        for part in &mut pending {
            if part.done { continue; }
            match &mut part.proposal {
                Proposal::ZoneChange(z) => {
                    if !live(cx.s(), z.object) || cx.s().obj(z.object).zone != z.from {
                        z.replaced = true;
                    } else if z.from.is(ZoneKind::Battlefield) {
                        if z.regenerated && (!z.destroy || crate::static_rules::cant_be_regenerated(cx, cx.cards(), z.object)) {
                            z.regenerated = false;
                            z.regeneration_shield = false;
                        }
                        z.controller = cx.s().obj(z.object).controller;
                    }
                }
                Proposal::LifeChange(l) if !cx.s().in_game(l.player) => l.amount = 0,
                _ => {}
            }
        }
        if one_event {
            see_alongside(&mut pending);
        }
        let mut options = Vec::new();
        for at in 0..pending.len() {
            // Card components are judged with their permanent's move.
            if pending[at].done || pending[at].enters || pending[at].dependency.is_some() { continue; }
            let part = &pending[at];
            if matches!(part.proposal, Proposal::LifeChange(l) if l.amount == 0) { pending[at].done = true; continue; }
            let found = occurrence_candidates(cx, &pending, at);
            if found.is_empty() { pending[at].done = true; continue; }
            let chosen = part.selected.filter(|c| found.contains(c)).or_else(|| {
                (found.len() == 1 && (is_static(found[0].origin) && static_replacement(cx, found[0]).optional.is_some()
                    || matches!(found[0].origin, Origin::Commander))).then_some(found[0])
            });
            pending[at].selected = chosen;
            let part = &pending[at];
            let actor = chosen.and_then(|c| taker(cx, c, &part.proposal)).unwrap_or_else(|| affected(cx, &part.proposal));
            options.push((at, actor, mixed_has_choice(cx, &part.proposal, &found)));
        }
        if options.is_empty() { break; }
        // One event's results: a player with effects on two or more of their results chooses which applies first (CR 616.1).
        if one_event && options.len() > 1 {
            let affected: Vec<PlayerId> = options.iter().map(|&(at, _, _)| affected(cx, &pending[at].proposal)).collect();
            for i in 0..options.len() {
                if affected.iter().enumerate().any(|(j, &p)| j != i && p == affected[i]) {
                    options[i].2 = true;
                }
            }
        }
        // One mandatory replacement requires no outer choice. Apply it in full, including its contained
        // instructions, before returning to outer choices (CR 616.1f–g).
        let chosen_at = if let Some(&(at, _, _)) = options.iter().find(|(_, _, choice)| !choice) { at } else {
            let Some(player) = cx.s().apnap().find(|p| options.iter().any(|(_, actor, _)| actor == p)) else { break };
            let theirs: Vec<_> = options.iter().filter(|(_, actor, _)| *actor == player).map(|(at, _, _)| *at).collect();
            if theirs.len() == 1 { theirs[0] } else {
                let occurrences = theirs.iter().map(|&at| mixed_occurrence(cx, pending[at].proposal, at)).collect();
                let ask = RequestKind::OrderReplacementOccurrences { occurrences };
                match cx.ask_told(player, ask) {
                    Ok(Answer::CostPayment(index)) if index < theirs.len() => theirs[index],
                    _ => theirs[0],
                }
            }
        };
        let found = occurrence_candidates(cx, &pending, chosen_at);
        let cards = cards_of(&pending, chosen_at);
        // Which of the two a merged token's chosen effect applies to: the permanent's move if it applies to that.
        let to_cards = |cx: &Cx, pending: &[MixedOccurrence], c: Candidate| cards.is_some_and(|_| {
            let part = &pending[chosen_at];
            !candidates(cx, &part.proposal, &part.applied, None, part.declined).contains(&c)
        });
        let part = &mut pending[chosen_at];
        if found.is_empty() { part.selected = None; continue; }
        let previously_selected = part.selected.take().filter(|c| found.contains(c));
        let selected = if let Some(c) = previously_selected { c } else if found.len() > 1 {
            let Some(pick) = cx.instruction(|cx| cx.own_text(false, |cx| choose(cx, &part.proposal, &found)), |_| true) else { continue };
            found[pick]
        } else { found[0] };
        // Ordering the effects and an optional controller's decision are separate choices.
        if previously_selected.is_none()
            && (is_static(selected.origin) && static_replacement(cx, selected).optional.is_some()
                || matches!(selected.origin, Origin::Commander))
        {
            part.selected = Some(selected);
            continue;
        }
        let at = match cards {
            Some(cards) if to_cards(cx, &pending, selected) => cards,
            _ => chosen_at,
        };
        let part = &mut pending[at];
        let before = part.proposal;
        let outer = std::mem::replace(&mut cx.lineage, part.applied.clone());
        let progress = cx.instruction(|cx| cx.own_text(false, |cx| apply_each(cx, &mut part.proposal, None, None, true, Some(selected), &mut part.declined, None)), |_| true);
        cx.lineage = outer;
        let applied_one = match progress {
            Some(DamageProgress::Expanded { added, applied }) => {
                debug_assert!(added.is_empty());
                part.applied = applied;
                part.enters = begins_an_entry(&before, &part.proposal);
                true
            }
            // A concession removed it before application; it has not had its opportunity yet.
            None => false,
        };
        // A merged token's card components go as the permanent does (CR 731.3d) until an effect for cards alone moves them
        // (CR 731.3e).
        if applied_one && let Some(cards) = cards {
            if at == cards {
                pending[cards].cards_moved |= pending[cards].proposal != before;
            } else if !pending[cards].cards_moved
                && let Proposal::ZoneChange(permanent) = pending[chosen_at].proposal
            {
                pending[cards].proposal = Proposal::ZoneChange(ZoneChange { is_card: true, ..permanent });
            }
        }
        if applied_one {
            // What one occurrence has become, or a concession, can have an effect now apply to an occurrence whose
            // previous scan found none. Its own lineage still prevents already-applied effects from applying again.
            for part in &mut pending { part.done = false; }
        }
    }
    cx.entering = outer_entering;
    for (at, (out, part)) in proposals.iter_mut().zip(pending).enumerate() {
        *out = part.proposal;
        if part.enters {
            entering.push((at, part.applied));
        }
    }
    true
}

/// Whether an effect is a static ability's replacement effect of its source: one it prints, or one it was given.
fn is_static(origin: Origin) -> bool {
    matches!(origin, Origin::Printed | Origin::Given(_))
}

/// The player whose "you" a static ability's effect has: its controller - for the permanent entering, the player it enters
/// under - or, for one functioning from a graveyard, its owner (CR 108.4a).
fn static_controller(cx: &Cx, c: Candidate, proposal: &Proposal) -> PlayerId {
    let def = static_replacement(cx, c);
    if def.in_graveyard { cx.s().obj(c.source).owner } else { controller_of(cx, c.source, proposal) }
}

/// Whether a static ability's effect is taken as it applies: one that is not optional always is; an optional one ("you
/// may ... instead", CR 614.1a) is its controller's to take (`takes`).
fn static_taken(cx: &mut Cx, c: Candidate, proposal: &Proposal) -> bool {
    let Some(question) = static_replacement(cx, c).optional else { return true };
    let controller = static_controller(cx, c, proposal);
    takes(cx, controller, c.source, question, Some(proposal))
}

/// Which of the ways a static ability's effect may change the event (`ReplacementDef::alternatives`) its controller chooses, once
/// for all of the event it applies to; None for an effect with only the one way (`ReplacementDef::apply`).
fn static_alternative(cx: &mut Cx, c: Candidate, proposal: &Proposal) -> Option<ReplacementApply> {
    let ways = static_replacement(cx, c).alternatives;
    if ways.is_empty() {
        return None;
    }
    let player = static_controller(cx, c, proposal);
    // The card whose text it is, that names the ways (`CardDef::labels`): of a copy, what it is a copy of.
    let card = printed_replacements(cx, c.source).nth(c.index as usize).map_or_else(|| cx.s().obj(c.source).card, |p| p.card);
    let ask = RequestKind::ChooseModes { source: c.source, modes: (0..ways.len() as u8).map(|n| Label::Card(card, n)).collect(), eligible: (0..ways.len() as u8).collect(), count: 1, at_most: 1, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
    let chosen = match cx.ask_core(player, ask, false) { Ok(Answer::Modes(chosen)) => chosen.first().copied().unwrap_or(0) as usize, _ => 0 };
    Some(ways[chosen])
}

/// Both standing and lasting effects use the same optional-choice procedure (CR 614.1a).
fn candidate_optional(cx: &Cx, c: Candidate) -> bool {
    match c.origin {
        Origin::Printed | Origin::Given(_) => static_replacement(cx, c).optional.is_some(),
        Origin::Granted(timestamp) => granted(cx, timestamp).is_some_and(|(_, d)| d.optional.is_some()),
        _ => false,
    }
}

/// Who is asked whether an effect applies once its turn comes, for one that asks: the controller of an optional one (`takes`),
/// or the owner of a commander (CR 903.9b). None for a mandatory one.
fn taker(cx: &Cx, c: Candidate, proposal: &Proposal) -> Option<PlayerId> {
    match c.origin {
        Origin::Commander => Some(cx.s().obj(c.source).owner),
        Origin::Granted(timestamp) if candidate_optional(cx, c) => granted(cx, timestamp).map(|(effect, _)| effect.controller),
        _ if candidate_optional(cx, c) => Some(static_controller(cx, c, proposal)),
        _ => None,
    }
}

/// What an effect has just made of the event, before anything else reads it. Damage quantities are nonnegative
/// even though their expression domain is signed (CR 107.1b). A token count is held at the most tokens a creation makes a
/// player (`ops::MOST_TOKENS_A_PLAYER_CONTROLS`, RX-11, `token_batch`): every effect that applies next starts from no more
/// than that, so "twice that many" and "three times that many" stay plain arithmetic however many doublers there are.
fn normalize(proposal: &mut Proposal) {
    match proposal {
        Proposal::Damage(d) => d.amount = d.amount.max(0),
        Proposal::TokenCreation(t) => t.count = t.count.min(crate::ops::MOST_TOKENS_A_PLAYER_CONTROLS as u32),
        _ => {}
    }
}

/// A static ability's effect (`is_static`), taken, applied to the event: what it changes of it, unless that is a redirection that can't be
/// (CR 614.9), and what it does to the game besides, when an event of its kind has that happen (`ReplacementKind::more_done`).
/// `way` is what it does of its alternatives, for one that has some (`static_alternative`).
fn apply_static(cx: &mut Cx, proposal: &mut Proposal, c: Candidate, way: Option<ReplacementApply>, applied: &[Applied], added: &mut Vec<DamageComponent>) {
    let source = c.source;
    let def = static_replacement(cx, c);
    let then = def.then;
    let controller = static_controller(cx, c, proposal);
    // One its source no longer has (`NO_REPLACEMENT`) does nothing.
    let Some(asker) = static_asker(cx, c, controller) else { return };
    // The text that gave it, for all it does (CR 612.3): its functions here and its `then`.
    let words = static_words(cx, c);
    let before = *proposal;
    let mut after = before;
    if let (Some(types), Proposal::ManaProduction(m)) = (def.mana_types, &mut after) {
        let choices = {
            let _text = words.map(|words| cx.ability_text(source, || words));
            types(&*cx, &asker, m.permanent, m.player)
        };
        if !choices.is_empty() {
            let choice = if choices.len() == 1 { 0 } else {
                let ask = RequestKind::ChooseModes { source, modes: choices.iter().copied().map(Label::ManaType).collect(), eligible: (0..choices.len() as u8).collect(), count: 1, at_most: 1, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
                match cx.ask_core(m.player, ask, false) { Ok(Answer::Modes(chosen)) => chosen.first().copied().unwrap_or(0) as usize, _ => 0 }
            };
            let total = m.total();
            m.mana = ManaPool::default();
            m.mana.0[choices[choice] as usize] = total;
        }
    } else {
        let _text = words.map(|words| cx.ability_text(source, || words));
        match way {
            Some(way) => way(&*cx, &asker, &mut after),
            None => def.reshape(&*cx, &asker, &mut after),
        }
    }
    normalize(&mut after);
    if !valid_redirection(&*cx, &before, |p| *p = after) { return; }
    let components = if let (Some(damage), Proposal::Damage(before), Proposal::Damage(after)) = (def.damage, before, after) {
        let _text = words.map(|words| cx.ability_text(source, || words));
        damage(&*cx, &asker, &before, &after)
    } else { Vec::new() };
    if !valid_damage_components(&*cx, &before, &components) { return; }
    *proposal = after;
    note_counters_by(&before, proposal, controller);
    note_put_by(&before, proposal, controller);
    added.extend(components);
    if let Some(then) = then {
        let parts = vec![Replaced { before, after: *proposal }];
        more_to_do(cx, def.kind, Afterward::Printed { then, key: (source, c.index, c.origin), asker, words, parts, applied: applied.to_vec() });
    }
    // "Draw two cards instead" (CR 121.6): the effect's controller's draws, made as it applies, as a `then`'s are.
    if def.draws > 0 {
        run_then(cx, applied, source, controller, |cx| crate::ops::draw_cards(cx, controller, def.draws));
    }
    // "Proliferate twice instead" (CR 701.34a): the effect's controller's proliferates, one after another, each a whole
    // proliferate with its own choice about the replaced one's source, made as the effect applies, as a `then`'s are - each
    // meeting the effects that have not yet had their opportunity at the proliferate (CR 614.5). A question one of them asks
    // that has no answer yet leaves the run to be redone with it, as a `then`'s does (`Cx::asked_at`).
    if def.proliferates > 0
        && let Proposal::Proliferate(replaced) = before
    {
        run_then(cx, applied, source, controller, |cx| {
            for _ in 0..def.proliferates {
                if crate::ops::proliferate(cx, controller, replaced.source).is_err() {
                    break;
                }
            }
        });
    }
    // "You win the game instead" (CR 104.2b): the effect's controller wins, if they can, as a `then` would have them win.
    if def.wins {
        run_then(cx, applied, source, controller, |cx| crate::ops::win_game(cx, controller));
    }
}

/// What is left to do of an event once it has happened (`event`): of the modified event, what an effect that applied to it
/// does besides reshaping it (CR 614.6, 121.7, 615.5), as it applied. One entry for an effect, however many parts of the event
/// it applied to (`after_the_event`).
pub(crate) enum Afterward {
    /// The counters an effect the core carries out removes from a permanent whose damage it prevented (CR 615.5): a shield
    /// counter (CR 122.1c), or one for each 1 damage (`PreventionAmount::CounterForEach`). Spoken for from the moment the
    /// effect applies (`counters_left`), and still on the permanent until the damage has been dealt.
    CountersRemoved { object: ObjectId, kind: CounterKind, n: u32 },
    /// A static ability's replacement or prevention effect's `then`, printed or given: the parts it applied to, and the effects
    /// that had applied to any of them by then (CR 614.5). `words` are those of the text that gave it, where that is not its
    /// source's own (`static_words`).
    Printed { then: ReplacementThen, key: Applied, asker: Asker, words: Option<Words>, parts: Vec<Replaced>, applied: Vec<Applied> },
    /// A lasting replacement effect's, the effect as it was as it first applied.
    Granted { then: cantrip_api::GrantedThen, effect: ContinuousEffect, asker: Asker, parts: Vec<Replaced>, applied: Vec<Applied> },
    /// What a `then` that was run with the event (`MoreDone::WithTheEvent`) returned that is an event of its own after it: the
    /// damage it deals, and the game a player loses.
    Settled { by: Doing, parts: Vec<Together> },
    /// A lasting prevention effect's, the effect as it was when it first applied to the event, with what it prevented of each
    /// part: its `then` (CR 615.5), the use of a "next time" (CR 615.8), and the life it gains with the damage's
    /// results (`prevention_gains`).
    Prevented { effect: ContinuousEffect, parts: Vec<Prevented> },
}

impl Afterward {
    /// Whether it is a part of the event itself, to happen with it (`MoreDone::WithTheEvent`): what a replacement effect does,
    /// never a prevention effect's, which follows the event (CR 615.5).
    fn with_the_event(&self) -> bool {
        match self {
            Afterward::Printed { key: (_, _, Origin::Printed | Origin::Given(_)), parts, .. } | Afterward::Granted { parts, .. } => {
                parts.first().is_some_and(|part| part.before.kind().more_done() == Some(MoreDone::WithTheEvent))
            }
            _ => false,
        }
    }

    /// Takes in `more` where it is the same effect's, of another part of the same event. An effect whose "you" is not the same
    /// for two parts does what it does for each.
    fn joined(&mut self, more: &mut Afterward) -> bool {
        let (applied, by) = match (self, more) {
            (Afterward::Printed { key, asker, parts, applied, .. }, Afterward::Printed { key: same, asker: you, parts: more, applied: by, .. })
                if key == same && asker.controller == you.controller =>
            {
                parts.append(more);
                (applied, by)
            }
            (Afterward::Granted { effect, parts, applied, .. }, Afterward::Granted { effect: same, parts: more, applied: by, .. })
                if effect.timestamp == same.timestamp =>
            {
                parts.append(more);
                (applied, by)
            }
            (Afterward::Prevented { effect, parts }, Afterward::Prevented { effect: same, parts: more }) if effect.timestamp == same.timestamp => {
                parts.append(more);
                return true;
            }
            _ => return false,
        };
        by.retain(|a| !applied.contains(a));
        applied.append(by);
        true
    }
}

/// An effect doing what it does besides changing an event (`Together`): its source and controller, who does it (CR 609.1), the
/// words of its text (CR 612), and the effects that had their opportunity at the event (CR 614.5).
#[derive(Clone)]
pub(crate) struct Doing {
    pub source: ObjectId,
    pub controller: PlayerId,
    pub words: Words,
    pub applied: Vec<Applied>,
}

impl Doing {
    /// `f` as the effect's doing.
    pub fn run<T>(&self, cx: &mut Cx, f: impl FnOnce(&mut Cx) -> T) -> T {
        let outer = std::mem::replace(&mut cx.lineage, self.applied.clone());
        let result = cx.as_ability(self.source, self.words, |cx| cx.acting_as(self.controller, f));
        cx.lineage = outer;
        result
    }
}

/// An event under way (`event`): what is to be done once it has happened.
#[derive(Default)]
pub(crate) struct UnderWay {
    /// In the order the effects first applied.
    rest: Vec<Afterward>,
    /// A permanent left the battlefield in it: what was exiled or phased out until it left comes back once all of the event,
    /// the rest of it included, has happened (CR 610.3, 610.4).
    left_battlefield: bool,
    /// The permanents whose own destruction in it something replaced. What an effect does instead of another part of the event
    /// destroys none of them again: destroyed in two ways at the same time is destroyed once (umbra armor's 2024-06-07 ruling).
    spared: Vec<ObjectId>,
    /// What the prevention effects applied to damage being formed in it have prevented, each with the effect that did and, of one
    /// applied separately to each source's damage, the source (`by_source`, `damage_prevented`).
    prevented: Vec<(PreventionApplied, Prevented)>,
}

/// Carries out an event: `f` works out every part of it, its replacement and prevention effects applied, makes it happen and
/// announces it - and then what those effects do besides (`Afterward`) is done, before the instruction or action that made
/// the event goes on, before state-based actions are checked and before triggered abilities are put on the stack (CR
/// 117.5). The one place that has it wait: "if there are any parts of the original event that haven't been replaced, those
/// parts occur first, then the card draws happen one at a time" (CR 121.7); "the rest of the effect takes place immediately
/// afterward" (CR 615.5).
///
/// Every verb that makes an event whose effects can have more to do (`ReplacementKind::more_done`) is carried out in one of
/// these, the outermost verb of the event opening it, so what happens at once waits for all that happens at once (damage with
/// the discards and sacrifices of one instruction, `ops::together`). An event made in the middle of another - what a
/// permanent costs to enter (CR 614.12a), a replaced draw's own instructions - is its own, done whole.
pub(crate) fn event<T>(cx: &mut Cx, f: impl FnOnce(&mut Cx) -> T) -> T {
    let outer = cx.g.afterward.replace(UnderWay::default());
    let happened = f(cx);
    let done = std::mem::replace(&mut cx.g.afterward, outer).unwrap_or_default();
    rest_of(cx, done.rest, &done.spared);
    if done.left_battlefield {
        crate::ops::return_until_left(cx);
    }
    happened
}

/// The event under way is not happening after all - its run stopped on a question, to be redone with the answer - and nothing
/// follows it.
pub(crate) fn event_stopped(cx: &mut Cx) {
    cx.g.afterward = Some(UnderWay::default());
}

/// A permanent left the battlefield in the event under way (`UnderWay::left_battlefield`).
pub(crate) fn left_battlefield(cx: &mut Cx) {
    match &mut cx.g.afterward {
        Some(event) => event.left_battlefield = true,
        None => crate::ops::return_until_left(cx),
    }
}

/// Something replaced the destruction of `permanent` in the event under way (`UnderWay::spared`).
pub(crate) fn spared(cx: &mut Cx, permanent: ObjectId) {
    if let Some(event) = &mut cx.g.afterward {
        event.spared.push(permanent);
    }
}

/// What an effect that has just applied to an event of `kind` does besides reshaping it, done when the kind of event has it
/// done (`ReplacementKind::more_done`).
fn more_to_do(cx: &mut Cx, kind: ReplacementKind, rest: Afterward) {
    match kind.more_done() {
        Some(MoreDone::WithTheEvent | MoreDone::AfterTheEvent) => after_the_event(cx, rest),
        Some(MoreDone::AsItApplies) | None => carry_out(cx, vec![rest], &[]),
    }
}

/// Kept until the event under way has happened (`event`): with what the same effect does of the event's other parts, if it
/// has applied to any.
fn after_the_event(cx: &mut Cx, mut rest: Afterward) {
    match &mut cx.g.afterward {
        Some(event) => {
            if !event.rest.iter_mut().any(|same| same.joined(&mut rest)) {
                event.rest.push(rest);
            }
        }
        None => {
            debug_assert!(false, "an effect with more to do applied to an event no `replace::event` carries out");
            rest_of(cx, vec![rest], &[]);
        }
    }
}

/// The counters of `kind` on `object` that no effect has spoken for in the event under way (`Afterward::CountersRemoved`).
fn counters_left(cx: &Cx, object: ObjectId, kind: CounterKind) -> u32 {
    let spoken_for: u32 = cx.g.afterward.iter().flat_map(|event| &event.rest).map(|rest| match rest {
        Afterward::CountersRemoved { object: of, kind: which, n } if (*of, *which) == (object, kind) => *n,
        _ => 0,
    }).sum();
    let on_it = cx.s().obj(object).counters(kind).max(0) as u32;
    on_it - spoken_for.min(on_it)
}

/// Whether a replacement effect that applied to the event under way does something with it (`with_the_event`).
pub(crate) fn more_with_the_event(cx: &Cx) -> bool {
    cx.g.afterward.as_ref().is_some_and(|event| event.rest.iter().any(Afterward::with_the_event))
}

/// What the replacement effects on the event under way, all of it formed and none of it done, do as a part of it (CR 614.6,
/// `MoreDone::WithTheEvent`), each with the effect it is of: their `then`s are run, and what they returned is the caller's to
/// make happen with the event. The damage they deal, and a loss of the game, wait until the event has happened (`Afterward::Settled`).
pub(crate) fn with_the_event(cx: &mut Cx) -> Vec<(Doing, Vec<Together>)> {
    if !more_with_the_event(cx) {
        return Vec::new();
    }
    let event = cx.g.afterward.as_mut().expect("the event under way");
    let (with, rest) = std::mem::take(&mut event.rest).into_iter().partition(Afterward::with_the_event);
    event.rest = rest;
    let run = cx.own_text(false, |cx| run_thens(cx, with));
    let mut done = Vec::with_capacity(run.len());
    for (by, parts) in run {
        let by = by.expect("a replacement effect's doing");
        let (deals, parts): (Vec<_>, Vec<_>) = parts.into_iter().partition(|part| matches!(part, Together::Damage { .. } | Together::LoseGame { .. }));
        if !deals.is_empty() && let Some(event) = &mut cx.g.afterward {
            event.rest.push(Afterward::Settled { by: by.clone(), parts: deals });
        }
        if !parts.is_empty() {
            done.push((by, parts));
        }
    }
    done
}

/// Does what is left to do of an event that has happened: what the replacement effects on it do instead, the rest of the
/// modified event (CR 614.6), and then what the prevention effects on it do, "immediately afterward" (CR 615.5). Only the first is
/// of the event itself, and so destroys none of `spared`.
fn rest_of(cx: &mut Cx, rest: Vec<Afterward>, spared: &[ObjectId]) {
    // Nothing more happens in a game the event has ended (CR 104.1): where every player would lose at once and one loss is
    // replaced, that player has won.
    if rest.is_empty() || cx.s().is_over() {
        return;
    }
    // Each effect's rest is its own text, its source's now, though a resolving ability's instructions made the event
    // (`Cx::own_text`).
    cx.instruction(|cx| cx.own_text(false, |cx| {
        let (instead, prevented): (Vec<_>, Vec<_>) = rest.into_iter()
            .partition(|r| matches!(r, Afterward::Granted { .. } | Afterward::Settled { .. } | Afterward::Printed { key: (_, _, Origin::Printed | Origin::Given(_)), .. }));
        carry_out(cx, instead, spared);
        carry_out(cx, prevented, &[]);
    }), |_| true);
    // The event is over with it: what it changed with no event is judged now (CR 603.8), as the event's own changes were when
    // it was announced.
    cx.judge_if_due();
}

/// Runs the `then` of each effect of `rest` (`run_thens`), and then has everything they returned, and the counters the core
/// takes off for what it carries out itself, happen as one event (`ops::together`), but for the destruction of what is `spared`
/// (`UnderWay::spared`).
fn carry_out(cx: &mut Cx, rest: Vec<Afterward>, spared: &[ObjectId]) {
    let done = run_thens(cx, rest);
    let parts: Vec<(Option<&Doing>, Together)> = done.iter().flat_map(|(by, with)| with.iter().map(move |&part| (by.as_ref(), part)))
        .filter(|(_, part)| !matches!(part, Together::Destroy { permanent, .. } | Together::DestroyNoRegen { permanent } if spared.contains(permanent)))
        .collect();
    let source = match parts.first() {
        Some((Some(by), _)) => by.source,
        Some((None, Together::RemoveCounters { from, .. })) => *from,
        _ => return,
    };
    callback_instructions(cx, source, |cx| crate::ops::together(cx, &parts));
}

/// Runs the `then` of each effect of `rest`, those of the active player's effects first, then each other player's in turn order
/// (CR 101.4, 121.2c), in the order they first applied: what each returned, nothing of it done yet, with the effect it is of. A
/// permanent one has named to sacrifice, or a card to exile, is on its way (`ops::moves_already`), so the next can't choose it as well.
fn run_thens(cx: &mut Cx, mut rest: Vec<Afterward>) -> Vec<(Option<Doing>, Vec<Together>)> {
    let listed = cx.s().moving_together.borrow().len();
    rest.sort_by_key(|r| match r {
        Afterward::CountersRemoved { .. } => None,
        Afterward::Printed { asker, .. } => cx.s().apnap().position(|p| p == asker.controller),
        Afterward::Settled { by, .. } => cx.s().apnap().position(|p| p == by.controller),
        Afterward::Granted { effect, .. } | Afterward::Prevented { effect, .. } => cx.s().apnap().position(|p| p == effect.controller),
    });
    let mut done: Vec<(Option<Doing>, Vec<Together>)> = Vec::with_capacity(rest.len());
    for rest in rest {
        done.push(match rest {
            Afterward::CountersRemoved { object, kind, n } => {
                let there = cx.s().obj(object).zone.is(ZoneKind::Battlefield);
                (None, if there { vec![Together::RemoveCounters { from: object, kind, count: n }] } else { Vec::new() })
            }
            Afterward::Settled { by, parts } => (Some(by), parts),
            Afterward::Printed { then, asker, words: given, parts, applied, .. } => {
                let words = given.unwrap_or_else(|| Query::words(&*cx, asker.source));
                let run = |cx: &mut Cx| run_then(cx, &applied, asker.source, asker.controller, |cx| then(cx, &asker, &parts));
                let with = if given.is_some() { cx.as_ability(asker.source, words, run) } else { run(cx) };
                (Some(Doing { source: asker.source, controller: asker.controller, words, applied }), with)
            }
            Afterward::Granted { then, effect, asker, parts, applied } => {
                let with = cx.effect_text(&effect, |cx| {
                    run_then(cx, &applied, effect.source, effect.controller, |cx| then(cx, &asker, effect.affected, &parts))
                });
                (Some(Doing { source: effect.source, controller: effect.controller, words: effect.words, applied }), with)
            }
            Afterward::Prevented { effect, parts } => {
                let EffectKind::Prevention { card, index, shield, .. } = effect.kind else { continue };
                if shield == Shield::NextTime {
                    used_up(cx, effect.timestamp);
                }
                let Some(then) = cx.cards().get(card).granted_preventions[index as usize].then else { continue };
                let asker = granted_prevention_asker(&*cx, &effect, card, index);
                let applied = cx.lineage.clone();
                let with = cx.effect_text(&effect, |cx| {
                    run_then(cx, &applied, effect.source, effect.controller, |cx| then.run()(cx, &asker, effect.affected, &parts))
                });
                (Some(Doing { source: effect.source, controller: effect.controller, words: effect.words, applied }), with)
            }
        });
        let named = done.last().into_iter().flat_map(|(_, with)| with)
            .filter_map(|part| match *part {
                Together::Sacrifice { permanent: named, .. } | Together::Exile { card: named } => Some(named),
                _ => None,
            });
        cx.s().moving_together.borrow_mut().extend(named);
    }
    cx.s().moving_together.borrow_mut().truncate(listed);
    done
}

/// A lasting effect a spell or ability made (CR 611.2), `e` with its definition `def`, applied to the event as a printed one
/// is (`apply_printed`). One that applies "the next time" is used up by the event (CR 614.1a): here, where `use_up`; by the
/// caller once it has applied to every part of the event, where not. Whether it applied.
fn apply_granted(
    cx: &mut Cx,
    proposal: &mut Proposal,
    source: ObjectId,
    e: ContinuousEffect,
    def: &'static GrantedReplacementDef,
    applied: &[Applied],
    use_up: bool,
    added: &mut Vec<DamageComponent>,
) -> bool {
    let (apply, then) = (def.apply, def.then);
    let Some(asker) = granted_asker(&*cx, source, &e) else { return false };
    let before = *proposal;
    let reads = WithWords::effect(&*cx, &e);
    let mut after = before;
    apply(&reads, &asker, e.affected, &mut after);
    normalize(&mut after);
    if !valid_redirection(&*cx, &before, |p| *p = after) { return false; }
    // "The next N damage ... is dealt to ... instead" (`GrantedReplacementDef::counted`): of the damage as it now is, as much as
    // the effect has left - or what its controller chose for this recipient, where it is divided among several
    // (`DividedShields`) - is dealt to the new recipient, and the rest as it would have been.
    if def.counted && let (Proposal::Damage(all), Proposal::Damage(elsewhere)) = (&mut *proposal, after) {
        let left = e.kind.replacement_value();
        let share = cx.damage.as_mut().and_then(|c| c.share.take()).unwrap_or(left);
        let taken = left.min(all.amount).min(share);
        all.amount -= taken;
        added.push(DamageComponent::Redirected { target: elsewhere.target, amount: taken });
        spend(cx, e.timestamp, taken);
        return true;
    }
    let components = if let (Some(damage), Proposal::Damage(before), Proposal::Damage(after)) = (def.damage, before, after) {
        damage(&reads, &asker, e.affected, &before, &after)
    } else { Vec::new() };
    if !valid_damage_components(&*cx, &before, &components) { return false; }
    *proposal = after;
    if use_up && def.once { used_up(cx, e.timestamp); }
    note_counters_by(&before, proposal, e.controller);
    note_put_by(&before, proposal, e.controller);
    added.extend(components);
    // "Instead it's turned face up and ...": the event goes on with the object so (CR 708.8, 614.6).
    if def.turns_face_up {
        cx.effect_text(&e, |cx| run_then(cx, applied, e.source, e.controller, |cx| cantrip_api::Game::turn_face_up(cx, e.affected, e.controller)));
    }
    if let Some(then) = then {
        let parts = vec![Replaced { before, after: *proposal }];
        more_to_do(cx, def.kind, Afterward::Granted { then, effect: e, asker, parts, applied: applied.to_vec() });
    }
    true
}

/// A "the next time" effect, used up by the event it applied to (CR 614.1a), ends.
fn used_up(cx: &mut Cx, timestamp: u32) {
    let effects_before = cx.s().effects.len();
    cx.st().effects_retain(|f| f.timestamp != timestamp);
    // An effect that ends changes the game with no event (CR 603.8).
    if cx.s().effects.len() < effects_before {
        cx.state_changed();
    }
}

/// Takes `amount` off what the effect has left to prevent (CR 615.7: "each 1 damage prevented reduces the shield by 1") or to
/// redirect, and ends it once it has none.
fn spend(cx: &mut Cx, timestamp: u32, amount: u32) {
    let Some(at) = cx.s().effects.iter().position(|e| e.timestamp == timestamp) else { return };
    let mut e = cx.s().effects[at];
    let Some(Numbered { left, .. }) = numbered(cx, &e) else { return };
    if amount >= left {
        used_up(cx, timestamp);
    } else if amount > 0 {
        e.kind = e.kind.with_left(left - amount);
        cx.st().effect_set(at, e);
    }
}

/// Applies the effects to one event that is several proposals - the groups of a token creation under one player, a
/// definition and copy each (`token_batch`) - as the one event it is (CR 614.1a). At each step the candidates are the effects
/// that apply to any of the groups and have not yet applied to the event; the affected player, the one whose tokens they
/// are, chooses one where there are several (CR 616.1); its "you may" is asked once; and it applies to every group it
/// applies to then, after which it has applied to the whole event and applies to none of it again (CR 614.5).
///
/// The tokens an effect adds to the event (`ReplacementDef::plus`) are groups of it from then on, after the others in
/// `parts`: the effects that have not yet applied to the event meet them (CR 616.1f), and those that have, the one that added
/// them among them, do not (CR 614.5). Beside each group, `made_for` holds the token asked for that its tokens are made for
/// (`token_batch`), which a group added for a group (`PlusCount::ForTheGroup`) takes from it; none for a token added for the
/// whole event.
///
/// The counters a permanent enters with that several players put on it (`counters_by_each`) are one event too, each player's
/// a part of it: an effect that applies whoever puts them applies to them all as one number (`as_one_number`).
fn apply_to_parts(cx: &mut Cx, parts: &mut Vec<Proposal>, made_for: &mut Vec<Option<usize>>) {
    cx.instruction(|cx| cx.own_text(false, |cx| apply_to_each_part(cx, parts, made_for)), |_| true);
}

/// The object a static ability's effect's "you" chooses as the effect applies to a token creation (`ReplacementDef::chosen`), with what
/// the choice is asked as: `part` is the first group of the event it applies to. Asked of no one when there is one object to
/// choose, and None when there is none. When the question has no answer yet the run goes on with the first and is replayed
/// with the answer, as a "you may" is (`takes`).
fn chosen_for(cx: &mut Cx, c: Candidate, part: &Proposal) -> Option<(Asker, cantrip_api::ReplacementChosen, ObjectId)> {
    let chosen = static_replacement(cx, c).chosen?;
    let you = static_controller(cx, c, part);
    let asker = static_asker(cx, c, you)?;
    let among = {
        let _text = static_text(cx, c);
        (chosen.among)(&*cx, &asker)
    };
    let first = *among.first()?;
    if among.len() == 1 {
        return Some((asker, chosen, first));
    }
    let ask = RequestKind::ChooseTarget {
        replacing: None,
        ability: None,
        label: "",
        slot_player: None,
        together: None,
        source: c.source,
        purpose: Purpose::CopyWhich,
        candidates: among.iter().copied().map(Target::Object).collect(),
        optional: false,
        least: 1,
        count: 1,
        any_number: false, obliged: None,
    };
    let publishes = if cx.publishes_choices() { crate::publishes(cx.s(), &ask) } else { None };
    let object = match cx.ask_publishing(you, ask, publishes) {
        Ok(Answer::Targets(t)) => t.first().and_then(|t| t.object()).unwrap_or(first),
        _ => first,
    };
    Some((asker, chosen, object))
}

/// What a static ability's effect that has just applied to a group of a token creation adds to the event (`ReplacementDef::plus`),
/// asked of the group as the effect left it, with the "you" `apply` had: a group for each `PlusCount::ForTheGroup`, made
/// for what this group is made for, into `added`; and the tokens for the event (`PlusCount::OneForTheEvent`) into `once`,
/// taken from the first group the effect names any for - the event gains them once, however many of its groups the effect
/// applied to.
fn plus_of(
    cx: &Cx,
    c: Candidate,
    part: &Proposal,
    made_for: Option<usize>,
    added: &mut Vec<(TokenCreation, Option<usize>)>,
    once: &mut Option<Vec<TokenCreation>>,
) {
    let def = static_replacement(cx, c);
    let (Some(plus), Proposal::TokenCreation(t)) = (def.plus, part) else { return };
    let Some(asker) = static_asker(cx, c, static_controller(cx, c, part)) else { return };
    let _text = static_text(cx, c);
    let mut for_the_event = Vec::new();
    for p in plus(cx, &asker, t) {
        let group = |count| TokenCreation { creator: t.creator, controller: t.controller, token: p.token, copy: p.copy, count };
        match p.count {
            PlusCount::OneForTheEvent => for_the_event.push(group(1)),
            PlusCount::ForTheGroup(0) => {}
            // Held as an effect's own count is (`normalize`).
            PlusCount::ForTheGroup(n) => added.push((group(n.min(crate::ops::MOST_TOKENS_A_PLAYER_CONTROLS as u32)), made_for)),
        }
    }
    if once.is_none() && !for_the_event.is_empty() {
        *once = Some(for_the_event);
    }
}

/// The event that `parts` are, as one proposal: the counters every player would put on the entering permanent, or of a token
/// creation its first group.
fn whole(parts: &[Proposal]) -> Proposal {
    let mut whole = parts[0];
    if let Proposal::Counters(all) = &mut whole {
        for part in &parts[1..] {
            let Proposal::Counters(c) = part else { continue };
            for (n, more) in all.counts.iter_mut().zip(c.counts) {
                *n += more;
            }
        }
    }
    whole
}

/// Whether `chosen` applies to the counters two or more players put on one entering permanent as one number: it applies to them
/// whoever puts them ("if one or more +1/+1 counters would be put on a creature you control, that many plus one ...", Hardened
/// Scales), and so has one opportunity at the one event (CR 614.5). One about who puts them ("if an opponent would put one or
/// more counters ..., they put half that many", Vorinclex, Monstrous Raider) applies to what each such player puts.
fn as_one_number(cx: &Cx, parts: &[Proposal], applied: &[Applied], chosen: Candidate) -> bool {
    let puts_some = |part: &&Proposal| matches!(part, Proposal::Counters(c) if c.counts.iter().any(|&n| n > 0));
    parts.iter().filter(puts_some).count() > 1
        && cx.s().apnap().all(|putter| {
            parts.iter().filter(puts_some).all(|part| {
                let Proposal::Counters(c) = part else { return false };
                let theirs = Proposal::Counters(CounterPlacement { putter, ..*c });
                candidates(cx, &theirs, applied, None, [None; 8]).contains(&chosen)
            })
        })
}

/// Applies an effect to the counters several players put on one entering permanent as one number (`as_one_number`), by `apply`.
/// Of what it leaves of a kind, each player but the first in `parts` puts the share of it that theirs was of the whole, rounded
/// down, and the first puts the rest: twice as many are twice each player's, and one more is the first's.
fn apply_as_one_number(cx: &mut Cx, parts: &mut [Proposal], apply: impl FnOnce(&mut Cx, &mut Proposal)) {
    let Proposal::Counters(before) = whole(parts) else { return };
    let mut all = Proposal::Counters(before);
    apply(cx, &mut all);
    let Proposal::Counters(rest) = &mut all else { return };
    let after = rest.counts;
    for part in &mut parts[1..] {
        let Proposal::Counters(theirs) = part else { continue };
        for (kind, n) in theirs.counts.iter_mut().enumerate().filter(|(_, n)| **n > 0) {
            *n = *n * after[kind] / before.counts[kind];
            rest.counts[kind] -= *n;
        }
    }
    parts[0] = all;
}

fn apply_to_each_part(cx: &mut Cx, parts: &mut Vec<Proposal>, made_for: &mut Vec<Option<usize>>) {
    let mut applied: Vec<Applied> = cx.lineage.clone();
    loop {
        for part in parts.iter_mut() {
            if let Proposal::Counters(c) = part {
                c.counts = without_banned(cx, c.object, c.controller, c.counts);
            }
        }
        let mut found: Vec<Vec<Candidate>> = parts.iter().map(|p| candidates(cx, p, &applied, None, [None; 8])).collect();
        let mut all: Vec<Candidate> = found.iter().flatten().copied().collect();
        all.sort_by_key(|c| (c.source, c.index, c.origin));
        all.dedup();
        let Some(&first) = all.first() else { return };
        let chosen = if all.len() > 1 && !all.iter().all(|c| prevents_all(cx, c)) {
            // Identical effects apply to the same groups of the event (RX-12).
            let alike = |_: &Cx, a: Candidate, b: Candidate| found.iter().all(|f| f.contains(&a) == f.contains(&b));
            let Some(pick) = choose_among(cx, &whole(parts), &all, parts, &alike) else { continue };
            all[pick]
        } else { first };
        if candidate_optional(cx, chosen)
            && cx.concessions_here()
        {
            found = parts.iter().map(|p| candidates(cx, p, &applied, None, [None; 8])).collect();
            if !found.iter().flatten().any(|c| *c == chosen) {
                continue;
            }
        }
        let Candidate { source, index, origin } = chosen;
        let one_number = as_one_number(cx, parts, &applied, chosen);
        applied.push((source, index, origin));
        let meets = |j: usize| found[j].iter().any(|c| (c.source, c.index, c.origin) == (source, index, origin));
        match origin {
            Origin::Printed | Origin::Given(_) => {
                let Some(at) = (0..parts.len()).find(|&j| meets(j)) else { continue };
                if !static_taken(cx, chosen, &parts[at]) {
                    continue;
                }
                if one_number {
                    apply_as_one_number(cx, parts, |cx, whole| apply_static(cx, whole, chosen, None, &applied, &mut Vec::new()));
                    continue;
                }
                let theirs = chosen_for(cx, chosen, &parts[at]);
                let (mut added, mut once) = (Vec::new(), None);
                let way = static_alternative(cx, chosen, &parts[at]);
                for j in (0..parts.len()).filter(|&j| meets(j)) {
                    if let (Some((asker, choice, object)), Proposal::TokenCreation(t)) = (&theirs, &mut parts[j]) {
                        let _text = static_text(cx, chosen);
                        (choice.apply)(&*cx, asker, *object, t);
                    }
                    let mut damage = Vec::new();
                    // Only a damage replacement adds damage (`ReplacementDef::with_damage`); these are no damage.
                    apply_static(cx, &mut parts[j], chosen, way, &applied, &mut damage);
                    plus_of(cx, chosen, &parts[j], made_for[j], &mut added, &mut once);
                }
                let added = added.into_iter().chain(once.into_iter().flatten().map(|t| (t, None)));
                for (t, from) in added {
                    parts.push(Proposal::TokenCreation(t));
                    made_for.push(from);
                }
            }
            Origin::Granted(timestamp) => {
                let Some((&e, def)) = granted(cx, timestamp) else { continue };
                // Only a damage replacement is about damage, and damage never comes here (`damage_event`).
                if def.optional.is_some_and(|q| !takes(cx, e.controller, source, q, None)) { continue; }
                let mut took = false;
                if one_number {
                    apply_as_one_number(cx, parts, |cx, whole| {
                        took = apply_granted(cx, whole, source, e, def, &applied, false, &mut Vec::new());
                    });
                }
                for j in (0..parts.len()).filter(|&j| meets(j) && !one_number) {
                    let mut added = Vec::new();
                    took |= apply_granted(cx, &mut parts[j], source, e, def, &applied, false, &mut added);
                }
                // Only a static ability's effect adds tokens (`ReplacementDef::plus`).
                if took && def.once {
                    used_up(cx, timestamp);
                }
            }
            // Only a static ability's or a lasting effect replaces anything but a zone change or damage.
            _ => {}
        }
    }
}

/// Where a replacement effect changed where an object goes (CR 614.1a), the object whose effect it is
/// (`ZoneChange::sent_by`): the source of one printed on a permanent or made by a spell or ability, or the moving object
/// itself for its own (flashback, madness, a commander's move, an entry's own "instead").
fn note_sent_by(before: &Proposal, after: &mut Proposal, source: ObjectId) {
    if let (Proposal::ZoneChange(b), Proposal::ZoneChange(a)) = (before, after)
        && a.to != b.to
    {
        a.sent_by = source;
    }
}

/// An effect that sends an object elsewhere replaces its arrival where it was going, which never happens (CR 614.6): what the
/// effects before it made of that arrival goes with it, and only what this one gives the new arrival is left. The counters it
/// would have entered the battlefield with (Deanna Troi's, then exiled by Containment Priest) are not on the card in exile, nor is it
/// the Mutant it would have entered as, and
/// the void counter Dauthi Voidwalker exiles it with is. So is a card exiled with a replacement effect's source only as the
/// direct result of that effect (CR 607.2b).
fn drop_replaced_arrival(before: &Proposal, after: &mut Proposal) {
    if let (Proposal::ZoneChange(b), Proposal::ZoneChange(a)) = (before, after)
        && a.to != b.to
    {
        if a.exiled_with == b.exiled_with {
            a.exiled_with = None;
        }
        a.subtypes = a.subtypes.minus(b.subtypes);
        for (n, replaced) in a.counters.iter_mut().zip(b.counters) {
            *n -= replaced;
        }
        if a.becomes == b.becomes {
            a.becomes = AlsoBecomes::NONE;
        }
    }
}

/// What one effect does to the event, and nothing else: its `apply`, with the "you" it has (`apply` does this and the rest).
/// For the outcomes an event could have (`mana_outcomes`, `redirects_all`), which do nothing to the game.
fn reshape(cx: &Cx, c: &Candidate, proposal: &mut Proposal) {
    let _others = cx.others_text();
    match c.origin {
        Origin::Printed | Origin::Given(_) => {
            let def = static_replacement(cx, *c);
            let Some(asker) = static_asker(cx, *c, controller_of(cx, c.source, proposal)) else { return };
            let _text = static_text(cx, *c);
            def.reshape(cx, &asker, proposal);
        }
        Origin::Granted(timestamp) => {
            let Some((e, def)) = granted(cx, timestamp) else { return };
            let Some(asker) = granted_asker(cx, c.source, e) else { return };
            let reads = WithWords::effect(cx, &e);
            (def.apply)(&reads, &asker, e.affected, proposal);
        }
        // No other kind of effect applies to the mana a permanent produces, or has damage dealt to somebody else.
        _ => {}
    }
}

/// Which mana a replacement effect could apply to (`mana_may_be_replaced`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ManaReplaced {
    /// What a permanent tapped for mana produces (CR 106.12b).
    tapped: bool,
    /// What any other spell or ability adds (`GrantedReplacementDef::any_mana`).
    added: bool,
}

impl ManaReplaced {
    /// Whether it could apply to the mana of an ability that `taps` its permanent for mana, or of one that doesn't.
    pub(crate) fn of(self, taps: bool) -> bool {
        if taps { self.tapped } else { self.added }
    }
}

/// Whether a replacement effect could apply to the mana a permanent tapped for mana produces (CR 106.12b): a permanent on the
/// battlefield whose card has one (`CardTable::mana_replaces`) or that could have been given one, or one a spell or ability made, still
/// lasting. The guard that keeps a tap for mana, and the advice on what one would produce, free of the production's proposal on
/// nearly every board. And whether one could apply to mana any other spell or ability adds, which is nearly never.
pub(crate) fn mana_may_be_replaced(cx: &Cx) -> ManaReplaced {
    mana_may_be_replaced_in(cx.s(), cx.cards())
}

/// Whether `id`, a permanent, was given a replacement effect whose end, as it leaves, may let mana be made that could not be: one of
/// the mana permanents produce, or, where some card is to move as mana is paid (`moves`), one that says where other objects go.
pub(crate) fn given_holds_back(cx: &Cx, id: ObjectId, moves: bool) -> bool {
    let holds = |def: &ReplacementDef| def.kind == ReplacementKind::ManaProduction || moves && def.kind == ReplacementKind::ZoneChange && !def.own_everywhere;
    (given_possible(cx, ReplacementKind::ManaProduction) || moves && given_possible(cx, ReplacementKind::ZoneChange))
        && given_replacements(cx, id).iter().any(|given| holds(given.def))
}

/// `mana_may_be_replaced`, of a position.
pub(crate) fn mana_may_be_replaced_in(s: &GameState, cards: &CardTable) -> ManaReplaced {
    let added = added_mana_may_be_replaced(s, cards);
    let tapped = added || s.battlefield().iter().any(|&id| cards.texts(s, s.obj(id)).any(|c| cards.mana_replaces[c.0 as usize]))
        || crate::layers::replacement_given_possible(cards, s, 1 << ReplacementKind::ManaProduction as u32)
        || s.effects.iter().any(|e| match e.kind {
            EffectKind::Replacement { card, index, .. } | EffectKind::ReplacementRule { card, index, .. } => {
                cards.get(card).granted_replacements[index as usize].kind == ReplacementKind::ManaProduction
            }
            _ => false,
        });
    ManaReplaced { tapped, added }
}

/// Whether an effect of a spell or ability lasts that replaces mana however it is added (`GrantedReplacementDef::any_mana`).
fn added_mana_may_be_replaced(s: &GameState, cards: &CardTable) -> bool {
    s.effects.iter().any(|e| match e.kind {
        EffectKind::ReplacementRule { card, index, .. } => cards.get(card).granted_replacements[index as usize].any_mana,
        _ => false,
    })
}

/// What a spell or ability of `player` adds instead of `made`, its source `source`, where no permanent tapped for mana produces it
/// (`ManaProduction::tapped`): each type of mana the replacement effects leave (CR 614.1a, 616.1), `made` itself nearly always.
pub(crate) fn added_mana(cx: &mut Cx, made: crate::Produced, source: ObjectId, player: Option<PlayerId>) -> Vec<crate::Produced> {
    let Some(player) = player.filter(|_| made.amount > 0 && source != ObjectId::NONE && added_mana_may_be_replaced(cx.s(), cx.cards())) else {
        return vec![made];
    };
    let mut mana = ManaPool::default();
    mana.0[made.mana as usize] = made.amount;
    let production = ManaProduction { permanent: source, player, to: made.to, mana, restriction: made.restriction, lasts: made.lasts, tapped: false };
    let left = mana_production(cx, production);
    Mana::ALL
        .into_iter()
        .filter(|&mana| left.mana.get(mana) > 0)
        .map(|mana| crate::Produced { to: left.to, mana, amount: left.mana.get(mana), restriction: left.restriction, lasts: left.lasts, kinds: made.kinds })
        .collect()
}

/// The mana a permanent tapped for mana produces (CR 106.12b): what is left of `production` once every replacement effect that
/// applies has, in the order its player chooses (CR 616.1), each once (CR 614.5).
pub(crate) fn mana_production(cx: &mut Cx, production: ManaProduction) -> ManaProduction {
    let mut proposal = Proposal::ManaProduction(production);
    apply(cx, &mut proposal);
    match proposal {
        Proposal::ManaProduction(production) => production,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// Every outcome the replacement effects could leave of the mana a permanent tapped for mana would produce (CR 106.12b,
/// 616.1): each order its player could apply those that apply in, each judged again on the event as the one before left it
/// (CR 616.1f), and each "you may" taken or declined - `production` itself where none applies. "Taking into account any
/// applicable replacement effects in any possible order" is what a permanent could produce (CR 106.7). Judged on the board as
/// it is, as `mana_production` would judge it, and doing nothing: an effect's `then` is not run. What the player has to pay
/// with (`mana::available::available`), the types a permanent could produce, and what a mana ability's row says it adds are read from
/// it, so they agree with the mana the tap produces.
pub(crate) fn mana_outcomes(cx: &Cx, production: ManaProduction) -> Vec<ManaProduction> {
    fn walk(cx: &Cx, proposal: Proposal, applied: &mut Vec<Applied>, seen: &mut Vec<(Vec<Applied>, Proposal)>, out: &mut Vec<ManaProduction>) {
        // The same effects applied, whatever their order, to the same event: the same outcomes from here (doublers alike).
        let mut key = applied.clone();
        key.sort();
        if seen.iter().any(|(a, p)| *a == key && *p == proposal) {
            return;
        }
        seen.push((key, proposal));
        let found = candidates(cx, &proposal, applied, None, [None; 8]);
        if found.is_empty() {
            if let Proposal::ManaProduction(m) = proposal
                && !out.contains(&m)
            {
                out.push(m);
            }
            return;
        }
        for c in found {
            applied.push((c.source, c.index, c.origin));
            // Declined, it has had its opportunity, and the event goes on as it was (CR 614.5, 616.1).
            let optional = candidate_optional(cx, c);
            if optional {
                walk(cx, proposal, applied, seen, out);
            }
            let alternatives = if is_static(c.origin) {
                let def = static_replacement(cx, c);
                if let (Some(types), Proposal::ManaProduction(m)) = (def.mana_types, proposal)
                    && let Some(asker) = static_asker(cx, c, controller_of(cx, c.source, &proposal)) {
                    let choices = { let _others = cx.others_text(); let _text = static_text(cx, c); types(cx, &asker, m.permanent, m.player) };
                    choices.into_iter().map(|mana| {
                        let mut next = m;
                        next.mana = ManaPool::default();
                        next.mana.0[mana as usize] = m.total();
                        Proposal::ManaProduction(next)
                    }).collect::<Vec<_>>()
                } else { Vec::new() }
            } else { Vec::new() };
            if alternatives.is_empty() {
                let mut next = proposal;
                reshape(cx, &c, &mut next);
                walk(cx, next, applied, seen, out);
            } else {
                for next in alternatives { walk(cx, next, applied, seen, out); }
            }
            applied.pop();
        }
    }
    let mut out = Vec::new();
    walk(cx, Proposal::ManaProduction(production), &mut cx.lineage.clone(), &mut Vec::new(), &mut out);
    out
}

/// The types an announced-X color combination could produce through the replacement effects on its tap (CR 106.7):
/// each listed color, at the totals that can make a difference. A fixed-output replacement (`FixedManaReplacement`)
/// reads only whether the total reaches its threshold and the source, so [1, first threshold), [first, second), ...
/// each take one path - the color survives, or the first replacement leaves a fixed pool - and each interval's least
/// total stands for all of it, the last, unbounded one included. Any other mana replacement is tried at one mana and
/// at two: each printed one reads no amount (Ritual of Subdual's and Deep Water's "instead of any other type") or
/// multiplies it (Mana Reflection), and none reads more than whether there are two or more (Damping Sphere's). Mixed
/// colors add no distinct output type: every such replacement maps each unit, or the whole total, alike.
pub(crate) fn combination_types(cx: &Cx, permanent: ObjectId, player: PlayerId, colors: ColorSet,
    total: Option<u32>, restriction: Option<ManaRestriction>, tapped: bool) -> u8 {
    if total == Some(0) { return 0; }
    let mut bounds = match total { Some(total) => vec![total], None => vec![1, 2] };
    if total.is_none() {
        let given = given_possible(cx, ReplacementKind::ManaProduction);
        for &id in cx.s().battlefield() {
            if !live(cx.s(), id) { continue; }
            if given {
                for given in given_replacements(cx, id) {
                    if given.def.kind != ReplacementKind::ManaProduction || cx.lineage.contains(&(id, 0, Origin::Given(given.held.instance))) { continue; }
                    let Some(rule) = given.def.fixed_mana else { continue };
                    let _text = given.text(cx, id);
                    if rule.minimum > 1 && (rule.source)(cx, &given.asker(id, cx.controller(id)), permanent, player) {
                        bounds.push(rule.minimum);
                    }
                }
            }
            if cx.lost_all_abilities(id) { continue; }
            for (index, printed) in printed_replacements(cx, id).enumerate() {
                let def = printed.def;
                if def.kind != ReplacementKind::ManaProduction || def.in_graveyard
                    || cx.lineage.contains(&(id, index as u8, Origin::Printed)) { continue; }
                let Some(rule) = def.fixed_mana else { continue };
                let asker = printed.asker(cx, id, cx.controller(id), RuleList::Replacements);
                if (rule.source)(cx, &asker, permanent, player) && rule.minimum > 1 {
                    bounds.push(rule.minimum);
                }
            }
        }
    }
    bounds.sort_unstable();
    bounds.dedup();
    let mut types = 0;
    for total in bounds {
        for color in colors.iter() {
            let mut mana = ManaPool::default();
            mana.0[color.mana() as usize] = total;
            for outcome in mana_outcomes(cx, ManaProduction { permanent, player, to: player, mana, restriction, lasts: ManaLasts::Step, tapped }) {
                for m in Mana::ALL {
                    if outcome.mana.get(m) > 0 { types |= 1 << m as u8; }
                }
            }
        }
    }
    types
}

/// Whether a replacement effect might change damage about to be dealt ("it deals that much damage plus 1 instead"): one a
/// spell or ability made, or a permanent's on the battlefield with a damage replacement. Asked before the damage is
/// proposed, so it only says the amounts may not stay as they are.
pub(crate) fn damage_may_change(cx: &Cx) -> bool {
    let cards = cx.cards();
    cx.s().effects.iter().any(|e| match e.kind {
        EffectKind::Replacement { card, index, .. } | EffectKind::ReplacementRule { card, index, .. } => {
            // A redirection of a number of damage is one of the effects the choice is for (`shields`).
            let def = &cards.get(card).granted_replacements[index as usize];
            def.kind == ReplacementKind::Damage && !def.counted
        }
        _ => false,
    }) || cx.s().battlefield().iter().any(|&id| {
        live(cx.s(), id)
            && !cx.lost_all_abilities(id)
            && cards.texts(cx.s(), cx.s().obj(id)).any(|c| cards.get(c).replacements.iter().any(|r| r.kind == ReplacementKind::Damage))
    }) || given_possible(cx, ReplacementKind::Damage)
}

/// A lasting effect that takes a number of damage and no more: a prevention shield of the next N damage (CR 615.7), or a
/// redirection of the next N damage (`GrantedReplacementDef::counted`, CR 614.9).
#[derive(Clone, Copy)]
pub(crate) struct Numbered {
    /// Whom the damage is dealt to, or `Target::None` for whoever its definition says.
    to: Target,
    /// How much it has left to prevent or redirect.
    left: u32,
    pub redirects: bool,
}

/// The effect `e` as one that takes a number of damage, if it is one.
fn numbered(cx: &Cx, e: &ContinuousEffect) -> Option<Numbered> {
    let counted = |card, index: u8| cx.cards().get(card).granted_replacements[usize::from(index)].counted;
    match e.kind {
        EffectKind::Prevention { to, shield: Shield::Next(left), .. } => Some(Numbered { to, left, redirects: false }),
        EffectKind::Replacement { card, index, to, value, .. } if counted(card, index) => Some(Numbered { to, left: value, redirects: true }),
        EffectKind::ReplacementRule { card, index, value, .. } if counted(card, index) => {
            Some(Numbered { to: Target::None, left: value, redirects: true })
        }
        _ => None,
    }
}

/// Whether the numbered effect `e` would take of this damage as it now is: it is about it, and the damage can be prevented (CR
/// 615.12) or dealt to the recipient it names instead (CR 614.9).
fn numbered_applies(cx: &Cx, e: &ContinuousEffect, n: Numbered, d: &DamageEvent) -> bool {
    if n.left == 0 || !(n.to == Target::None || n.to == d.target) || !(e.kind.outlives(e.affected) || live(cx.s(), e.affected)) {
        return false;
    }
    let reads = WithWords::effect(cx, e);
    match e.kind {
        EffectKind::Prevention { card, index, .. } => {
            damage_can_be_prevented(cx, d)
                && (cx.cards().get(card).granted_preventions[index as usize].applies)(&reads, &granted_prevention_asker(cx, e, card, index), e.affected, d)
        }
        _ => {
            let (Some((_, def)), Some(asker)) = (granted(cx, e.timestamp), granted_asker(cx, e.source, e)) else { return false };
            let proposal = Proposal::Damage(*d);
            (def.applies)(&reads, &asker, e.affected, &proposal)
                && valid_redirection(cx, &proposal, |after| (def.apply)(&reads, &asker, e.affected, after))
        }
    }
}

/// The effects of a number of damage that would apply to some of it (`shields`), taken together.
#[derive(Debug)]
pub(crate) struct Shields {
    /// The source of the first of them.
    pub by: ObjectId,
    /// How much they have left to take between them, in the published bounded u32 domain.
    pub left: u32,
    /// Whether each of them redirects what it takes: none prevents it.
    pub redirect: bool,
}

/// The prevention shields and the redirections of a number of damage that would apply to this damage (CR 615.7, 614.9), taken
/// together. None where none applies.
pub(crate) fn shields(cx: &Cx, d: &DamageEvent) -> Option<Shields> {
    let mut found: Option<Shields> = None;
    for e in &cx.s().effects {
        let Some(n) = numbered(cx, e) else { continue };
        if numbered_applies(cx, e, n, d) {
            let all = found.get_or_insert(Shields { by: e.source, left: 0, redirect: true });
            all.left += n.left;
            all.redirect &= n.redirects;
        }
    }
    found
}

/// Whether an effect of a number of damage over whatever its source would damage (`Target::None`) reaches several recipients of
/// these `hits` and cannot cover them all, so that how much of it each gets is chosen as it applies (`DividedShields`).
pub(crate) fn shield_divided(cx: &Cx, hits: &[DamageEvent]) -> bool {
    cx.s().effects.iter().any(|e| {
        let Some(n) = numbered(cx, e).filter(|n| n.to == Target::None) else { return false };
        let reached: Vec<&DamageEvent> = hits.iter().filter(|d| d.amount > 0 && numbered_applies(cx, e, n, d)).collect();
        reached.iter().any(|d| d.target != reached[0].target) && reached.iter().map(|d| d.amount).sum::<u32>() > n.left
    })
}

/// How much of the damage as it now is the prevention effect or redirection `e` is about: all of it, or the part its definition
/// says (CR 615.1, 616.1f).
fn part_covered(cx: &Cx, e: &ContinuousEffect, d: &DamageEvent) -> u32 {
    let EffectKind::Prevention { card, index, .. } = e.kind else { return d.amount };
    match cx.cards().get(card).granted_preventions[index as usize].portion {
        None => d.amount,
        Some(portion) => (portion.amount)(&WithWords::effect(cx, e), &granted_prevention_asker(cx, e, card, index), d).min(d.amount),
    }
}

/// Whether a prevention effect may prevent this damage (CR 615.12).
fn damage_can_be_prevented(cx: &Cx, d: &DamageEvent) -> bool {
    crate::ops::damage_can_be_prevented(cx, d.source, d.target, d.combat)
}

/// The life the prevention effects that prevented some of a damage event gain as part of it ("you gain life equal to the
/// damage prevented this way", `GrantedPreventionDef::gain_prevented`): one gain for each such effect, by its controller
/// (CR 609.1), of all it prevented of the event, in the order the effects first applied. CR 615.5 has the rest of a
/// prevention effect take place immediately after the prevention; CR 120.4's Worship and Awe Strike example places this
/// gain in the damage event itself ([5 damage is dealt to the defending player, the defending player gains 5 life]), so
/// it is one of the event's life results (CR 120.4c), replaced with the others and announced with them.
pub(crate) fn prevention_gains(cx: &Cx) -> Vec<(PlayerId, i64)> {
    cx.g.afterward.iter().flat_map(|event| &event.rest).filter_map(|rest| {
        let Afterward::Prevented { effect, parts } = rest else { return None };
        let EffectKind::Prevention { card, index, .. } = effect.kind else { return None };
        cx.cards().get(card).granted_preventions[index as usize].gain_prevented
            .then(|| (effect.controller, parts.iter().map(|p| i64::from(p.amount)).sum()))
    }).collect()
}

/// One application of a prevention effect to simultaneous damage (CR 615.13): the effect and, of one applied separately to each
/// source's damage, the source.
type PreventionApplied = (Applied, Option<ObjectId>);

/// Whether the prevention effect is applied separately to the damage of each source dealing some at the same time (CR 615.10): a
/// static ability's about what "a source" would deal, absorb among them (CR 702.64a). Else it is applied once to all of it.
fn by_source(cx: &Cx, key: Applied) -> bool {
    match key.2 {
        Origin::Prevention | Origin::GivenPrevention(_) => matches!(
            static_prevention(cx, key).amount,
            PreventionAmount::AllOfEachSource | PreventionAmount::Specific(_) | PreventionAmount::Relative(_)
        ),
        Origin::Absorb => true,
        _ => false,
    }
}

/// Prevents `amount` of the damage (CR 615.1) by the prevention effect `by`, to be recorded once all of the damage event is
/// formed (`damage_prevented`).
fn prevent(cx: &mut Cx, d: &mut DamageEvent, amount: u32, by: Applied) {
    let amount = amount.min(d.amount);
    if amount == 0 {
        return;
    }
    d.amount -= amount;
    let prevented = Prevented { source: d.source, target: d.target, amount, combat: d.combat };
    let source = by_source(cx, by).then_some(d.source);
    match &mut cx.g.afterward {
        Some(event) => event.prevented.push(((by, source), prevented)),
        // Damage a test forms by itself, no event's.
        None => cx.emit(prevention_event(prevented, by.0, 0)),
    }
}

fn prevention_event(p: Prevented, by: ObjectId, effect: u32) -> Event {
    Event::DamagePrevented { source: p.source, target: p.target, amount: p.amount, combat: p.combat, by, effect }
}

/// Records what was prevented of the damage event under way, now formed (CR 615.6), and has it trigger what it triggers: the
/// whole event's as one batch, each application of a prevention effect told from the others by a number of its own
/// (`Event::DamagePrevented`), so an ability triggers once for each time one was applied to any of the simultaneous damage (CR
/// 615.13).
pub(crate) fn damage_prevented(cx: &mut Cx) {
    let Some(under_way) = &mut cx.g.afterward else { return };
    if under_way.prevented.is_empty() {
        return;
    }
    let prevented = std::mem::take(&mut under_way.prevented);
    let mut effects: Vec<PreventionApplied> = Vec::new();
    let events: Vec<Event> = prevented.into_iter().map(|(by, p)| {
        let effect = effects.iter().position(|e| *e == by).unwrap_or_else(|| {
            effects.push(by);
            effects.len() - 1
        });
        prevention_event(p, by.0.0, effect as u32)
    }).collect();
    cx.emit_batch(&events, None);
}

/// An object about to change zones (CR 614.1a, 614.1c): what remains of the move once every effect has applied.
pub fn zone_change(cx: &mut Cx, change: ZoneChange) -> ZoneChange {
    zone_change_of(cx, change, None)
}

/// `zone_change` of an object no entry was prepared for. Where an effect has it enter the battlefield instead, the change as that
/// effect left it, with the effects applied so far: what modifies its entry is still to apply (`ops::entry_in_place`).
pub(crate) fn zone_change_or_entry(cx: &mut Cx, change: ZoneChange) -> (ZoneChange, Option<Vec<Applied>>) {
    if !zone_change_possible(cx, &change) {
        return (change, None);
    }
    let mut proposal = Proposal::ZoneChange(change);
    let applied = apply_while(cx, &mut proposal, None, None, None);
    match proposal {
        Proposal::ZoneChange(change) => (change, applied),
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// `zone_change` of a permanent about to enter as `enters_as` says, its own replacements applied already.
pub(crate) fn zone_change_of(cx: &mut Cx, change: ZoneChange, enters_as: Option<&Entering>) -> ZoneChange {
    if !zone_change_possible(cx, &change) {
        return change;
    }
    let mut proposal = Proposal::ZoneChange(change);
    // One a replacement gives a subtype, or makes something more, is judged from then on (`ops::rejudge_entering`), and no longer once its entry is settled.
    let unjudged = (!cx.entering.as_ref().is_some_and(|w| w.object == change.object)).then(|| cx.entering.clone());
    apply_to_observed(cx, &mut proposal, None, enters_as, None);
    if let Some(outer) = unjudged {
        cx.entering = outer;
    }
    match proposal {
        Proposal::ZoneChange(change) => change,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// Counters that would be put on a permanent, or that one enters with (CR 122.6, 614.1a): how many of each kind
/// remain once every effect has applied. The permanent is judged as it is now, or as it would exist on the
/// battlefield if it is entering (CR 614.12). `putter` puts them (CR 122.6a). `effect` says an effect puts them, not a
/// cost or a turn-based action (`CounterPlacement::effect`). Called by the put path, `crate::counters`, alone.
pub(crate) fn counters(
    cx: &mut Cx,
    object: ObjectId,
    controller: PlayerId,
    putter: PlayerId,
    entering: bool,
    effect: bool,
    counts: [i32; CounterKind::COUNT],
) -> [i32; CounterKind::COUNT] {
    if counts.iter().all(|&n| n <= 0) {
        return counts;
    }
    // CR 101.2, 122.6: counters of a kind the permanent can't have put on it are not put on it (Melira, Sylvok Outcast's
    // "creatures you control can't have -1/-1 counters put on them"), entering with them included; no replacement effect sees
    // them, and none adds them back.
    let counts = without_banned(cx, object, controller, counts);
    if !possible(cx, Some(object)) || counts.iter().all(|&n| n <= 0) {
        return counts;
    }
    let mut proposal = Proposal::Counters(CounterPlacement { object, controller, entering, counts, putter, effect });
    apply(cx, &mut proposal);
    match proposal {
        Proposal::Counters(placement) => without_banned(cx, placement.object, placement.controller, placement.counts),
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// `counters`, of an entering permanent several players put counters on as it enters (CR 122.6a): what each puts, as `counts`
/// has them, once every effect has applied. They are one event, its entering, at which each effect has one opportunity (CR
/// 614.5): two players' counters are not each given Hardened Scales's one more.
pub(crate) fn counters_by_each<const N: usize>(
    cx: &mut Cx,
    object: ObjectId,
    controller: PlayerId,
    counts: [(PlayerId, [i32; CounterKind::COUNT]); N],
) -> [[i32; CounterKind::COUNT]; N] {
    let mut parts: Vec<Proposal> = counts.iter().map(|&(putter, counts)| {
        let counts = without_banned(cx, object, controller, counts);
        Proposal::Counters(CounterPlacement { object, controller, entering: true, counts, putter, effect: true })
    }).collect();
    if possible(cx, Some(object)) {
        apply_to_parts(cx, &mut parts, &mut vec![None; N]);
    }
    std::array::from_fn(|at| match parts[at] {
        Proposal::Counters(c) => without_banned(cx, object, controller, c.counts),
        _ => unreachable!("an effect cannot change the kind of the event"),
    })
}

/// `counts` less every kind `object`, controlled by `controller`, can't have put on it (CR 101.2, 122.6).
pub(crate) fn without_banned(cx: &Cx, object: ObjectId, controller: PlayerId, mut counts: [i32; CounterKind::COUNT]) -> [i32; CounterKind::COUNT] {
    for (i, n) in counts.iter_mut().enumerate() {
        if *n > 0 && crate::static_rules::counters_banned(cx, cx.cards(), object, controller, CounterKind::ALL[i]) {
            *n = 0;
        }
    }
    counts
}

/// Counters `putter` would put on a player (CR 122.6, 122.6a): how many of each kind remain once every effect has applied.
/// Called by the put path, `crate::counters`, alone.
pub(crate) fn player_counters(cx: &mut Cx, player: PlayerId, putter: PlayerId, counts: crate::counters::PlayerCounts) -> crate::counters::PlayerCounts {
    if !possible(cx, None) {
        return counts;
    }
    let crate::counters::PlayerCounts { poison, energy, experience, rad, contract } = counts;
    let mut proposal = Proposal::PlayerCounters(PlayerCounters { player, putter, poison, energy, experience, rad, contract });
    apply(cx, &mut proposal);
    match proposal {
        Proposal::PlayerCounters(c) => crate::counters::PlayerCounts {
            poison: c.poison, energy: c.energy, experience: c.experience, rad: c.rad, contract: c.contract,
        },
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// An instruction to draw cards (CR 121.2a): how many are drawn once every effect that changes the number has
/// applied, before any individual draw.
pub fn draw_count(cx: &mut Cx, player: PlayerId, count: u32) -> u32 {
    if !possible(cx, None) {
        return count;
    }
    let mut proposal = Proposal::DrawInstruction(DrawInstruction { player, count });
    apply(cx, &mut proposal);
    match proposal {
        Proposal::DrawInstruction(d) => d.count,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// The instruction's modified count, and whether a replacement actually applied. Neither declining an optional
/// effect nor finding a replacement of a different event counts. No receipt is stored in the game state.
pub fn draw_count_with_receipt(cx: &mut Cx, player: PlayerId, count: u32) -> (u32, bool) {
    if !possible(cx, None) {
        return (count, false);
    }
    let mut proposal = Proposal::DrawInstruction(DrawInstruction { player, count });
    let mut replaced = false;
    apply_to_observed(cx, &mut proposal, None, None, Some(&mut replaced));
    match proposal {
        Proposal::DrawInstruction(d) => (d.count, replaced),
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// An instruction to mill cards (CR 701.17a): how many are milled once every effect that changes the number has applied
/// (CR 614.1a), before any card moves.
pub fn mill_count(cx: &mut Cx, player: PlayerId, count: u32) -> u32 {
    if !possible(cx, None) {
        return count;
    }
    let mut proposal = Proposal::Mill(MillInstruction { player, count });
    apply(cx, &mut proposal);
    match proposal {
        Proposal::Mill(m) => m.count,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// An instruction to scry (CR 701.22a): how many cards are looked at once every effect that changes the number has applied (CR
/// 614.1a), before any is.
pub fn scry_count(cx: &mut Cx, player: PlayerId, count: u32) -> u32 {
    if !possible(cx, None) {
        return count;
    }
    let mut proposal = Proposal::Scry(ScryInstruction { player, count });
    apply(cx, &mut proposal);
    match proposal {
        Proposal::Scry(s) => s.count,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// A player about to learn (CR 701.48a): whether an effect has replaced it (CR 614.1a), so that it does not happen (CR 614.6). What the
/// effect does instead, its `then`, is done as it applies. A card in their graveyard may have such an effect (`graveyard_replaces`).
pub fn would_learn(cx: &mut Cx, player: PlayerId) -> bool {
    if !graveyard_replaces(cx, player, ReplacementKind::Learn) && !possible(cx, None) {
        return false;
    }
    let mut proposal = Proposal::Learn(Learn { player, replaced: false });
    apply(cx, &mut proposal);
    matches!(proposal, Proposal::Learn(Learn { replaced: true, .. }))
}

/// How many loyalty counters one event's damage removes from `permanent`, of the `amount` it would (CR 120.3c), once every effect that
/// changes that result has applied (CR 120.4c, 614.1a). `amount` is no more than it has.
pub fn loyalty_loss(cx: &mut Cx, permanent: ObjectId, amount: u32) -> u32 {
    if amount == 0 || !possible(cx, None) {
        return amount;
    }
    let controller = cx.s().obj(permanent).controller;
    let mut proposal = Proposal::LoyaltyLoss(LoyaltyLoss { permanent, controller, amount });
    apply(cx, &mut proposal);
    match proposal {
        Proposal::LoyaltyLoss(l) => l.amount,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// An instruction to copy a spell (CR 707.10) that would make `count` copies: how many `copier` makes once every effect that
/// changes the number has applied (CR 614.1a), before any of them is put onto the stack.
pub fn spell_copy_count(cx: &mut Cx, spell: ObjectId, copier: PlayerId, count: u32) -> u32 {
    if count == 0 || !possible(cx, None) {
        return count;
    }
    let mut proposal = Proposal::SpellCopies(SpellCopies { copier, spell, count });
    apply(cx, &mut proposal);
    match proposal {
        Proposal::SpellCopies(c) => c.count,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// A permanent about to connive (CR 701.50): the effects that replace it apply, each once (CR 614.5), doing what they do
/// in its place ("instead you draw a card", their `then`); the connive then goes on as it is. Two of them draw two cards.
pub fn would_connive(cx: &mut Cx, creature: ObjectId, count: u32) {
    if possible(cx, None) {
        apply(cx, &mut Proposal::Connive(Connive { creature, count }));
    }
}

/// A permanent about to explore (CR 701.44): the effects that replace it apply, each once (CR 614.5), doing what they do in
/// its place ("instead you scry 1", their `then`); the explore then goes on as it is. Two of them scry twice.
pub fn would_explore(cx: &mut Cx, creature: ObjectId) {
    if possible(cx, None) {
        apply(cx, &mut Proposal::Explore(Explore { creature }));
    }
}

/// A player about to proliferate (CR 701.34a), before anything is chosen: whether an effect has replaced the proliferate
/// (CR 614.1a), so that it does not happen (CR 614.6). What the effect does instead - "proliferate twice instead"
/// (`ReplacementDef::proliferates`), each of those a proliferate of its own that meets the effects not yet applied to this
/// one (CR 614.5, `Cx::lineage`) - is done as it applies. Nothing is looked at in a game where no replacement effect could
/// apply (`possible`).
pub fn would_proliferate(cx: &mut Cx, player: PlayerId, source: ObjectId) -> bool {
    if !possible(cx, None) {
        return false;
    }
    let mut proposal = Proposal::Proliferate(Proliferate { player, source, replaced: false });
    apply(cx, &mut proposal);
    matches!(proposal, Proposal::Proliferate(Proliferate { replaced: true, .. }))
}

/// A player about to lose the game (CR 104.3b-e, 903.10a): whether an effect has replaced the loss (CR 614.1a), so that they
/// don't lose (CR 614.6). What the effect does instead is done once the event the loss is a part of is over (`event`): the other
/// players who would lose with them have lost, and the state-based actions performed at the same time are done (CR 704.3). Asked
/// only about a loss nothing forbids (CR 614.17c). Nothing is looked at in a game where no replacement effect could apply (`possible`).
pub(crate) fn would_lose(cx: &mut Cx, player: PlayerId, reason: LossReason) -> bool {
    if !possible(cx, None) {
        return false;
    }
    let mut proposal = Proposal::GameLoss(GameLoss { player, reason, replaced: false });
    apply(cx, &mut proposal);
    matches!(proposal, Proposal::GameLoss(GameLoss { replaced: true, .. }))
}

/// Whether a lasting replacement effect a spell or ability made watches for events of `kind` (CR 611.2, 614.1): the guard of
/// the events only such an effect replaces - a permanent becoming tapped, a creature assigning combat damage - which no
/// card's own static ability does, or could have been given to an object (`AbilityDef::Replacement`).
pub(crate) fn lasting_replaces(cx: &Cx, kind: ReplacementKind) -> bool {
    let cards = cx.cards();
    cx.s().effects.iter().any(|e| match e.kind {
        EffectKind::Replacement { card, index, .. } | EffectKind::ReplacementRule { card, index, .. } => {
            cards.get(card).granted_replacements[index as usize].kind == kind
        }
        _ => false,
    }) || given_possible(cx, kind)
}

/// An untapped permanent about to become tapped meets the effects that would replace it (CR 701.26a, 614.1, 616.1), each
/// doing what it does as it applies: Illusionary Mask's turns it face up. Whether it is still an untapped permanent to tap
/// (`ops::tap_quietly`, which then taps it). Out of line, reached only where some lasting effect is in the game.
#[cold]
#[inline(never)]
pub(crate) fn tap(cx: &mut Cx, permanent: ObjectId) -> bool {
    if !lasting_replaces(cx, ReplacementKind::Tap) {
        return true;
    }
    let mut proposal = Proposal::Tap(Tap { permanent, controller: cx.s().obj(permanent).controller });
    apply(cx, &mut proposal);
    live(cx.s(), permanent) && cx.s().obj(permanent).zone.is(ZoneKind::Battlefield) && !cx.s().obj(permanent).tapped
}

/// An attacking or blocking creature about to assign combat damage meets the effects that would replace it (CR 510.1, 614.1,
/// 616.1), each doing what it does as it applies: Illusionary Mask's turns it face up, and it then assigns as it is
/// (`turn::combat_damage`).
pub(crate) fn combat_damage_assignment(cx: &mut Cx, creature: ObjectId) {
    let mut proposal = Proposal::CombatDamageAssignment(CombatDamageAssignment { creature, controller: cx.s().obj(creature).controller });
    apply(cx, &mut proposal);
}

/// A permanent about to untap (CR 701.26b): the event once every effect that replaces it has applied, each once (CR 614.5),
/// its controller ordering several (CR 616.1) - stun counters' (CR 122.1d) among them. Nothing is changed here: the caller
/// carries out the untap, or what replaced it, with the event's other untaps (`ops::untap_together_in`, CR 614.6).
pub(crate) fn untap(cx: &mut Cx, untap: Untap) -> Untap {
    let mut proposal = Proposal::Untap(untap);
    apply(cx, &mut proposal);
    match proposal {
        Proposal::Untap(u) => u,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// One card about to be drawn (CR 121.1, 121.6): whether an effect has replaced the draw, so that nothing is drawn. What
/// the effect does instead is done as it applies, before the draws of an instruction to draw several go on (CR 121.6b).
pub fn draw_replaced(cx: &mut Cx, player: PlayerId) -> bool {
    if !possible(cx, None) && !graveyard_replaces(cx, player, ReplacementKind::Draw) {
        return false;
    }
    let mut proposal = Proposal::Draw(CardDraw { player, replaced: false });
    apply(cx, &mut proposal);
    matches!(proposal, Proposal::Draw(CardDraw { replaced: true, .. }))
}

/// A token to be made, as the replacements of its creation left it (`token_batch`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewToken {
    pub card: CardId,
    pub copy: Option<Copiable>,
    /// Who creates it, and so owns it (CR 111.2).
    pub creator: PlayerId,
    /// Under whose control it is created: the creator, unless an effect said otherwise (CR 616.1b).
    pub controller: PlayerId,
}

impl NewToken {
    /// One no effect has replaced: `creator` creates it under their own control.
    pub fn asked(&(card, copy, creator): &(CardId, Option<Copiable>, PlayerId)) -> NewToken {
        NewToken { card, copy, creator, controller: creator }
    }
}

/// Apply token-creation replacements to a creation, grouped by definition, copy and creator (CR 614.1a). Return the
/// resulting counts and token types. The creation is one event: the tokens each player would create are replaced together,
/// that player ordering the effects (CR 616.1), each asked once and applied once to all of them (`apply_to_parts`).
///
/// Beside each token made is the token asked for that it is one of "those tokens" for (CR 614.1a: an effect that changes how
/// many or what kind of tokens are made still makes those tokens), as its place in `tokens`: a run's tokens are dealt out
/// over the places of its run in turn, so under Doubling Season each place asked for has two. A token an effect added for a
/// group ("that many", "one of each": `PlusCount::ForTheGroup`) stands for the tokens asked for that the group stands for,
/// dealt out over them in the same way; one added for the whole event ("those tokens plus a [token]") stands for none.
///
/// A count is held at `ops::MOST_TOKENS_A_PLAYER_CONTROLS` as each effect applies (`normalize`), so doublers of doublers
/// never take one past what a `u32` holds, none of their arithmetic needs to saturate and no run is longer than that. How
/// many of them each player has room for is judged as they enter (`ops::token_room`, in `create_tokens_entering`), where a
/// token that is not created leaves its place to the next.
pub fn token_batch(cx: &mut Cx, tokens: &[(CardId, Option<Copiable>, PlayerId)]) -> Option<(Vec<NewToken>, Vec<Option<usize>>)> {
    if !possible(cx, None) {
        return None;
    }
    // The runs of one definition, copy and creator, in the order given, and where each starts.
    let mut groups: Vec<TokenCreation> = Vec::new();
    let mut starts: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let (token, copy, creator) = tokens[i];
        starts.push(i);
        let mut count = 0u32;
        while i < tokens.len() && tokens[i] == (token, copy, creator) {
            count += 1;
            i += 1;
        }
        groups.push(TokenCreation { creator, controller: creator, token, copy, count });
    }
    // CR 616.1b: whose they are comes before how many and what they are.
    let changed_hands = created_under_whom(cx, &mut groups, &mut starts);
    let mut after = groups.clone();
    // The groups an effect added to the event (`ReplacementDef::plus`), each with the run its tokens are made for, if any.
    let mut added: Vec<(TokenCreation, Option<usize>)> = Vec::new();
    // Each player's, the affected player's (CR 616.1), in turn order (CR 101.4).
    let mut done: Vec<PlayerId> = Vec::new();
    let order = in_turn_order(cx, groups.iter().map(|g| g.controller));
    for n in 0..groups.len() {
        let g = groups[order.as_ref().map_or(n, |order| order[n])];
        if done.contains(&g.controller) {
            continue;
        }
        done.push(g.controller);
        let theirs: Vec<usize> = (0..groups.len()).filter(|&j| groups[j].controller == g.controller).collect();
        let mut parts: Vec<Proposal> = theirs.iter().map(|&j| Proposal::TokenCreation(groups[j])).collect();
        let mut made_for: Vec<Option<usize>> = theirs.iter().map(|&j| Some(j)).collect();
        apply_to_parts(cx, &mut parts, &mut made_for);
        let mut parts = parts.into_iter().zip(made_for).map(|(part, run)| match part {
            Proposal::TokenCreation(t) => (t, run),
            _ => unreachable!("an effect cannot change the kind of the event"),
        });
        for (&j, (t, _)) in theirs.iter().zip(parts.by_ref()) {
            after[j] = t;
        }
        added.extend(parts);
    }
    // Keep the final replacement’s token definition and copy values (CR 614.1a).
    let changed = changed_hands || !added.is_empty() || groups.iter().zip(&after).any(|(b, a)| a.count != b.count || a.token != b.token || a.copy != b.copy);
    if !changed {
        return None;
    }
    // Who creates them and under whose control is settled before `apply_to_parts`, which changes neither.
    let made = |a: &TokenCreation, b: &TokenCreation| NewToken { card: a.token, copy: a.copy, creator: b.creator, controller: b.controller };
    let mut out: Vec<NewToken> = Vec::with_capacity(tokens.len());
    let mut stands_for: Vec<Option<usize>> = Vec::with_capacity(tokens.len());
    for ((b, a), &start) in groups.iter().zip(&after).zip(&starts) {
        out.extend(std::iter::repeat_n(made(a, b), a.count as usize));
        stands_for.extend((0..a.count as usize).map(|t| Some(start + t % b.count as usize)));
    }
    for &(a, run) in &added {
        out.extend(std::iter::repeat_n(made(&a, &a), a.count as usize));
        stands_for.extend((0..a.count as usize).map(|t| run.map(|j| starts[j] + t % groups[j].count as usize)));
    }
    Some((out, stands_for))
}

/// Damage about to be dealt (CR 614.1a, 120.3): what remains of it once every effect has applied - how much, and whom it
/// is dealt to, which a redirection ("is dealt to this creature instead") changes, after which the effects not yet
/// applied are judged again against the new recipient and its controller orders them (CR 614.6, 616.1f).
#[cfg(test)]
pub(crate) fn damage(cx: &mut Cx, event: DamageEvent) -> DamageEvent {
    if !possible(cx, None) && shield_damage_applies(cx, &event).is_none() {
        return event;
    }
    let mut proposal = Proposal::Damage(event);
    apply_to(cx, &mut proposal, None);
    match proposal {
        Proposal::Damage(event) => event,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

/// One source's damage to one recipient after the entire event is formed.
/// Private provenance retains original returns without fragmenting the damage
/// record seen by prevention, toxic or damage triggers.
pub(crate) struct DamagePart {
    pub event: DamageEvent,
    pub origins: Vec<(Option<usize>, i64)>,
}

impl DamagePart {
    fn original(event: DamageEvent, index: usize) -> Self {
        Self { event: DamageEvent { amount: event.amount.max(0), ..event }, origins: vec![(Some(index), i64::from(event.amount))] }
    }

    /// Reductions consume the caller's stable assignment order. Increases keep
    /// each assignment's proportional share; remainders stay in that same order.
    /// Attribution never creates separate native damage events.
    fn resize(&mut self, total: i64) {
        let total = total.max(0);
        let before: i64 = self.origins.iter().map(|(_, n)| *n).sum();
        if total <= before {
            let mut remove = before - total;
            for (_, n) in &mut self.origins {
                let take = (*n).min(remove);
                *n -= take;
                remove -= take;
            }
        } else if before > 0 {
            let mut assigned = 0;
            for (_, n) in &mut self.origins {
                *n = (i128::from(*n) * i128::from(total) / i128::from(before)) as i64;
                assigned += *n;
            }
            let mut remainder = total - assigned;
            for (_, n) in &mut self.origins {
                if remainder == 0 { break; }
                *n += 1;
                remainder -= 1;
            }
        } else if total > 0 {
            self.origins.push((None, total));
        }
    }

    fn take(&mut self, mut amount: i64) -> Vec<(Option<usize>, i64)> {
        let mut taken = Vec::new();
        for (origin, n) in &mut self.origins {
            let part = (*n).min(amount);
            if part > 0 { taken.push((*origin, part)); }
            *n -= part;
            amount -= part;
        }
        taken
    }
}

struct PendingDamage {
    part: DamagePart,
    applied: Vec<Applied>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct DamageScope {
    source: ObjectId,
    target: Target,
    combat: bool,
}
impl DamageScope {
    fn of(d: &DamageEvent) -> Self {
        Self {
            source: d.source,
            target: d.target,
            combat: d.combat,
        }
    }
}
#[derive(Clone)]
struct PreventionReceipt {
    effect: Applied,
    scope: DamageScope,
    capacity: u32,
    spent: u32,
}
/// Ephemeral specific-allowance receipts for one native damage event. Pure replacement components share them;
/// nested damage calls are separate events at another time and save/restore an independent context (615.10).
/// No position, history, observation or per-card scratch field retains it.
#[derive(Clone, Default)]
pub(crate) struct DamageContext {
    receipts: Vec<PreventionReceipt>,
    /// How much of the damage about to meet a shield it prevents, where that was chosen (`DividedShields`, `share_of_source`),
    /// taken as the shield applies.
    share: Option<u32>,
}
impl DamageContext {
    fn allowance(&self, effect: Applied, scope: DamageScope) -> Option<(u32, u32)> {
        self.receipts
            .iter()
            .find(|r| r.effect == effect && r.scope == scope)
            .map(|r| (r.capacity, r.spent))
    }
    fn freeze(&mut self, effect: Applied, scope: DamageScope, capacity: u32) {
        if self.allowance(effect, scope).is_none() {
            self.receipts.push(PreventionReceipt {
                effect,
                scope,
                capacity,
                spent: 0,
            });
        }
    }
    fn applied(&mut self, effect: Applied, scope: DamageScope, spent: u32) {
        // The allowance is frozen as the effect first applies to the event (`freeze`).
        let Some(r) = self.receipts.iter_mut().find(|r| r.effect == effect && r.scope == scope) else { return };
        r.spent += spent;
    }
}

fn same_damage(a: &DamageEvent, b: &DamageEvent) -> bool {
    DamageScope::of(a) == DamageScope::of(b)
}
fn is_prevention(origin: Origin) -> bool {
    matches!(
        origin,
        Origin::Protection(_)
            | Origin::Prevention
            | Origin::GivenPrevention(_)
            | Origin::Absorb
            | Origin::GrantedPrevention(_)
            | Origin::ShieldCounter
    )
}
/// Whether the effect `key` prevents a specific amount of what one source deals at one time (CR 615.10, 702.64b), its allowance kept
/// by `DamageContext`.
fn specific(cx: &Cx, key: Applied) -> bool {
    match key.2 {
        Origin::Prevention | Origin::GivenPrevention(_) => matches!(static_prevention(cx, key).amount, PreventionAmount::Specific(_)),
        Origin::Absorb => true,
        _ => false,
    }
}
fn groups(parts: &[PendingDamage]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        if let Some(group) = out
            .iter_mut()
            .find(|g| same_damage(&parts[g[0]].part.event, &p.part.event))
        {
            group.push(i);
        } else {
            out.push(vec![i]);
        }
    }
    out
}
fn aggregate(parts: &[PendingDamage], indices: &[usize]) -> DamagePart {
    let mut event = parts[indices[0]].part.event;
    event.amount = 0;
    let mut origins = Vec::new();
    for &i in indices {
        event.amount += parts[i].part.event.amount;
        event.heal_marked |= parts[i].part.event.heal_marked;
        event.shielded = event.shielded.or(parts[i].part.event.shielded);
        origins.extend_from_slice(&parts[i].part.origins);
    }
    origins.sort_by_key(|(origin, _)| origin.unwrap_or(usize::MAX));
    DamagePart { event, origins }
}
fn eligibility(cx: &Cx, parts: &[PendingDamage], group: &[usize], key: Applied) -> Vec<usize> {
    if specific(cx, key) {
        let scope = DamageScope::of(&parts[group[0]].part.event);
        // Freeze only when chosen; a zero first application is still an explicit allowance of zero.
        match cx.damage.as_ref().and_then(|c| c.allowance(key, scope)) {
            Some((capacity, spent)) if capacity <= spent => Vec::new(),
            _ => group.to_vec(),
        }
    } else {
        group
            .iter()
            .copied()
            .filter(|&i| !parts[i].applied.contains(&key))
            .collect()
    }
}

fn formed_candidates(cx: &Cx, parts: &[PendingDamage], group: &[usize]) -> Vec<Candidate> {
    let event = aggregate(parts, group).event;
    candidates_for(cx, &Proposal::Damage(event), &[], None, [None; 8], &|key| {
        let eligible = eligibility(cx, parts, group, key);
        // The part an effect has not had its opportunity at may be damage already prevented to 0, which is no event to
        // replace any more (CR 615.1, 614.6), whatever else the group holds.
        if eligible.is_empty() {
            return None;
        }
        let part = aggregate(parts, &eligible).event;
        (part.amount > 0).then_some(Proposal::Damage(part))
    })
}
fn ancestors(parts: &[PendingDamage], selected: &[usize], key: Applied) -> Vec<Applied> {
    let mut out = Vec::new();
    for &i in selected {
        for &a in &parts[i].applied {
            if a != key && !out.contains(&a) {
                out.push(a);
            }
        }
    }
    out
}
/// Use the established exact attribution policy over the selected quantity, without coalescing its effect histories.
fn resize_selected(parts: &mut [PendingDamage], selected: &[usize], total: i64) {
    let mut slots = Vec::new();
    for &i in selected {
        for (j, &(origin, n)) in parts[i].part.origins.iter().enumerate() {
            slots.push((origin.unwrap_or(usize::MAX), i, j, n));
        }
    }
    slots.sort_by_key(|&(origin, i, j, _)| (origin, i, j));
    let mut allocation = DamagePart {
        event: parts[selected[0]].part.event,
        origins: slots
            .iter()
            .enumerate()
            .map(|(k, s)| (Some(k), s.3))
            .collect(),
    };
    allocation.resize(total);
    for (slot, n) in allocation.origins {
        if let Some(slot) = slot {
            let (_, i, j, _) = slots[slot];
            parts[i].part.origins[j].1 = n;
        } else {
            parts[selected[0]].part.origins.push((None, n));
        }
    }
    for &i in selected {
        parts[i].part.event.amount = parts[i].part.origins.iter().map(|(_, n)| *n).sum::<i64>().max(0) as u32;
    }
}
fn distribute(
    parts: &mut Vec<PendingDamage>,
    selected: &[usize],
    after: DamageEvent,
    added: Vec<DamageComponent>,
    mut lineage: Vec<Applied>,
    key: Applied,
) {
    let redirected: i64 = added
        .iter()
        .map(|c| match c {
            DamageComponent::Redirected { amount, .. } => i64::from(*amount),
            _ => 0,
        })
        .sum();
    resize_selected(
        parts,
        selected,
        i64::from(after.amount) + redirected,
    );
    if !lineage.contains(&key) {
        lineage.push(key);
    }
    for &i in selected {
        let amount = parts[i].part.event.amount;
        parts[i].part.event = DamageEvent { amount, ..after };
        if !parts[i].applied.contains(&key) {
            parts[i].applied.push(key);
        }
    }
    for component in added {
        match component {
            DamageComponent::Additional(event) => {
                let event = DamageEvent {
                    amount: event.amount.max(0),
                    ..event
                };
                let applied = lineage.clone();
                parts.push(PendingDamage {
                    part: DamagePart {
                        event,
                        origins: vec![(None, i64::from(event.amount))],
                    },
                    applied,
                });
            }
            DamageComponent::Redirected { target, amount } => {
                let mut left = amount.max(0);
                let mut order = selected.to_vec();
                order.sort_by_key(|&i| {
                    (
                        parts[i]
                            .part
                            .origins
                            .iter()
                            .filter_map(|(o, n)| (*n > 0).then_some(*o).flatten())
                            .min()
                            .unwrap_or(usize::MAX),
                        i,
                    )
                });
                for i in order {
                    let take = left.min(parts[i].part.event.amount);
                    if take == 0 {
                        continue;
                    }
                    let origins = parts[i].part.take(i64::from(take));
                    parts[i].part.event.amount -= take;
                    let event = DamageEvent {
                        target,
                        amount: take,
                        heal_marked: false,
                        shielded: None,
                        ..after
                    };
                    // The redirected part is the same event modified (CR 614.5): every effect that has had its
                    // opportunity at it, a prevention effect among them, has had it at what it became.
                    let applied = parts[i].applied.clone();
                    parts.push(PendingDamage {
                        part: DamagePart { event, origins },
                        applied,
                    });
                    left -= take;
                }
            }
        }
    }
}
fn finish_damage(parts: &[PendingDamage]) -> Vec<DamagePart> {
    let mut out: Vec<_> = groups(parts).iter().map(|g| aggregate(parts, g)).collect();
    out.sort_by_key(|p| {
        p.origins
            .iter()
            .filter_map(|(origin, amount)| (*amount > 0).then_some(*origin).flatten())
            .min()
            .unwrap_or(usize::MAX)
    });
    out
}
/// Who is asked about the damage of `group` next, `found` being what applies to it: its player or controller where they order
/// several effects (CR 616.1), else who may take the one that comes (`taker`). None where what comes is asked of nobody.
fn asked_of(cx: &Cx, parts: &[PendingDamage], group: &[usize], damage: &DamageEvent, found: &[Candidate]) -> Option<PlayerId> {
    let proposal = Proposal::Damage(*damage);
    if orders_damage(cx, parts, damage, found)
        && identical_sets(cx, std::slice::from_ref(&proposal), found, &|cx, a, b| alike_on(cx, parts, group, a, b)).len() > 1
    {
        return Some(affected(cx, &proposal));
    }
    taker(cx, found[0], &proposal)
}
/// Whether the order of the effects found on `damage`, some of the event's `parts`, could matter: not of one alone, nor of
/// several that each prevent it all, unless something tells those apart.
fn orders_damage(cx: &Cx, parts: &[PendingDamage], damage: &DamageEvent, found: &[Candidate]) -> bool {
    found.len() > 1 && (!found.iter().all(|c| prevents_all(cx, c)) || tells_effects_apart(cx, parts, damage))
}
/// Whether it shows which of several effects that each prevent all of `damage` prevents it: an ability that could trigger on
/// damage being prevented triggers once for each effect that prevents any (CR 615.13), and other sources deal the recipient
/// damage in the same event, which the same effect or another may prevent.
fn tells_effects_apart(cx: &Cx, parts: &[PendingDamage], damage: &DamageEvent) -> bool {
    parts.iter().any(|p| p.part.event.target == damage.target && !same_damage(&p.part.event, damage))
        && crate::settle::listened(cx, &cx.cards().damage_prevented)
}
/// Identical effects have had their opportunity at the same parts of the damage (CR 614.5, RX-12).
fn alike_on(cx: &Cx, parts: &[PendingDamage], group: &[usize], a: Candidate, b: Candidate) -> bool {
    let eligible = |c: Candidate| eligibility(cx, parts, group, (c.source, c.index, c.origin));
    eligible(a) == eligible(b)
}

/// The order the assignments of one damage event meet their effects in where one player is asked about them: as listed, or as
/// they chose for their shields (CR 615.7). Whose question comes next is `damage_event_inner`'s to find.
struct DamagePlan {
    order: Vec<DamageScope>,
    established: Vec<DamageScope>,
    shields: Vec<u32>,
    choosers: Vec<(DamageScope, PlayerId)>,
    eligible: Vec<DamageScope>,
    /// The players who have chosen which damage their shields prevent first, each as their damage's turn came (CR 101.4).
    sourced: Vec<PlayerId>,
}
impl DamagePlan {
    fn new(cx: &Cx, events: &[DamageEvent]) -> Self {
        let order: Vec<DamageScope> = events.iter().filter(|e| there(cx, e)).map(DamageScope::of).collect();
        Self {
            established: order.clone(),
            order,
            shields: Self::shields(cx),
            choosers: events.iter().map(|e| (DamageScope::of(e), affected(cx, &Proposal::Damage(*e)))).collect(),
            eligible: events
                .iter()
                .filter(|e| shields(cx, e).is_some())
                .map(DamageScope::of)
                .collect(),
            sourced: Vec::new(),
        }
    }
    /// The player who has yet to say which of the damage dealt them or theirs their shields prevent first (CR 615.7), where a
    /// shield applies to `damage`.
    fn unsourced(&self, cx: &Cx, damage: &DamageEvent) -> Option<PlayerId> {
        let player = affected(cx, &Proposal::Damage(*damage));
        (self.eligible.contains(&DamageScope::of(damage)) && !self.sourced.contains(&player)).then_some(player)
    }
    /// `player` chooses which damage their shields prevent first (CR 615.7), as their turn for it comes (`unsourced`).
    fn order_sources(&mut self, cx: &mut Cx, events: &[DamageEvent], player: PlayerId) {
        self.sourced.push(player);
        let places = |scopes: &[DamageScope]| -> Vec<usize> {
            scopes.iter().filter_map(|scope| events.iter().position(|e| DamageScope::of(e) == *scope)).collect()
        };
        let mut plan = crate::ops::DamageSourceOrder { order: places(&self.order), established: places(&self.established) };
        crate::ops::damage_source_order(cx, events, player, &mut plan);
        let scopes = |places: Vec<usize>| places.into_iter().map(|i| DamageScope::of(&events[i])).collect();
        self.order = scopes(plan.order);
        self.established = scopes(plan.established);
    }
    fn shields(cx: &Cx) -> Vec<u32> {
        cx.s()
            .effects
            .iter()
            .filter_map(|e| numbered(cx, e).map(|_| e.timestamp))
            .collect()
    }
    fn valid(&self, cx: &Cx, events: &[DamageEvent]) -> bool {
        events.iter().filter(|e| there(cx, e)).all(|e| {
            self.order.contains(&DamageScope::of(e))
                && self
                    .choosers
                    .contains(&(DamageScope::of(e), affected(cx, &Proposal::Damage(*e))))
        }) && Self::shields(cx).iter().all(|t| self.shields.contains(t))
            && events
                .iter()
                .filter(|e| shields(cx, e).is_some())
                .all(|e| self.eligible.contains(&DamageScope::of(e)))
    }
}
/// The shield of a number over whatever its source would damage (`Target::None`) that `c` is, if it is one: Refraction Trap's
/// "the next 3 damage that a source of your choice would deal to you and/or permanents you control"; or a redirection of as much
/// (Harm's Way).
fn shield_over_several(cx: &Cx, c: Candidate) -> Option<(ContinuousEffect, Numbered)> {
    numbered_candidate(cx, c).filter(|(_, n)| n.to == Target::None)
}

/// The effect of a number of damage that `c` is, if it is one (`numbered`).
fn numbered_candidate(cx: &Cx, c: Candidate) -> Option<(ContinuousEffect, Numbered)> {
    let (Origin::GrantedPrevention(timestamp) | Origin::Granted(timestamp)) = c.origin else { return None };
    let e = *cx.s().effects.iter().find(|e| e.timestamp == timestamp)?;
    numbered(cx, &e).map(|n| (e, n))
}

/// A player left the game before a question about the event, which its participants are to be worked out again for.
struct Conceded;

/// The recipients of one damage event as `damage_event_inner` has them now.
struct Recipients<'a> {
    parts: &'a [PendingDamage],
    grouped: &'a [Vec<usize>],
    events: &'a [DamageEvent],
    order: &'a [usize],
}
impl Recipients<'_> {
    /// Whether the effect `by` applies to the damage at `at` and has yet to.
    fn meets(&self, cx: &Cx, at: usize, by: Candidate) -> bool {
        formed_candidates(cx, self.parts, &self.grouped[at]).contains(&by)
    }
    /// The player who divides the shield `by` among the damage at `at` and that of other recipients, where it is such a shield.
    fn divider(&self, cx: &Cx, at: usize, by: Candidate) -> Option<PlayerId> {
        let (e, _) = shield_over_several(cx, by)?;
        self.order.iter().any(|&i| i != at && self.meets(cx, i, by)).then_some(e.controller)
    }
    /// The effects of a number of damage that apply to the damage at `at` and have yet to.
    fn numbered_at(&self, cx: &Cx, at: usize) -> Vec<Candidate> {
        formed_candidates(cx, self.parts, &self.grouped[at]).into_iter().filter(|&c| numbered_candidate(cx, c).is_some()).collect()
    }
    /// How much of the damage at `at` the numbered effect `by` could take.
    fn covered(&self, cx: &Cx, at: usize, by: Candidate) -> u32 {
        let Some((e, _)) = numbered_candidate(cx, by) else { return 0 };
        part_covered(cx, &e, &aggregate(self.parts, &eligibility(cx, self.parts, &self.grouped[at], (by.source, by.index, by.origin))).event)
    }
    /// How much of the damage at `at` the numbered effect `by` takes, where other sources would deal its recipient damage it
    /// applies to at the same time: "the player or the controller of the permanent chooses which damage the shield prevents",
    /// each 1 of it (CR 615.7), so some of one source's and some of another's. The source at `at` has been chosen for it, so 1
    /// at the least, and what the others can't make up for. None where there is nothing to choose; `Conceded` where a
    /// concession has changed who there is.
    fn share_of_source(&self, cx: &mut Cx, at: usize, by: Candidate) -> Result<Option<u32>, Conceded> {
        let Some((_, Numbered { left, redirects, .. })) = numbered_candidate(cx, by) else { return Ok(None) };
        let to = self.events[at].target;
        let others: u32 = self.order.iter()
            .filter(|&&i| i != at && self.events[i].target == to && self.meets(cx, i, by))
            .map(|&i| self.covered(cx, i, by))
            .sum();
        let most = self.covered(cx, at, by).min(left);
        if others == 0 || most < 2 {
            return Ok(None);
        }
        // The others' damage may yet become more or less: then what they can take isn't known, and what they turn out not to
        // take is this damage's again (`DividedShields::reopen`).
        let least = if damage_may_change(cx) { 1 } else { (left - others.min(left)).clamp(1, most) };
        if least == most {
            return Ok(None);
        }
        if cx.concessions_here() {
            return Err(Conceded);
        }
        let heading = if redirects {
            "Redirect how much of this source's damage? The rest is redirected from the other sources' damage"
        } else {
            "Prevent how much of this source's damage? The rest of the shield is for the other sources' damage"
        };
        let chooser = affected(cx, &Proposal::Damage(self.events[at]));
        // Unanswered yet, the run goes on with the most and is replayed with the answer (`Cx::ask_core`).
        Ok(Some(match cx.ask_told(chooser, RequestKind::ChooseNumber { source: self.events[at].source, least, most, heading }) {
            Ok(Answer::Announce(n)) => n,
            _ => most,
        }))
    }
    /// Which damage of `to` its numbered effects take next, its player or controller choosing the source (CR 615.7) wherever
    /// two sources' damage meets the same effect and the effects might not take it all. The damage at `at` where nothing is
    /// to choose.
    fn next_source(&self, cx: &mut Cx, at: usize) -> Result<usize, Conceded> {
        let to = self.events[at].target;
        let met: Vec<(usize, Vec<Candidate>)> =
            self.order.iter().filter(|&&i| self.events[i].target == to).map(|&i| (i, self.numbered_at(cx, i))).collect();
        let shared = |c: &Candidate| met.iter().filter(|(_, its)| its.contains(c)).count() > 1;
        let rivals: Vec<&(usize, Vec<Candidate>)> = met.iter().filter(|(_, its)| its.iter().any(shared)).collect();
        let mut effects: Vec<Candidate> = Vec::new();
        for &c in rivals.iter().flat_map(|(_, its)| its) {
            if !effects.contains(&c) {
                effects.push(c);
            }
        }
        let numbers: Vec<Numbered> = effects.iter().filter_map(|&c| Some(numbered_candidate(cx, c)?.1)).collect();
        let left: u32 = numbers.iter().map(|n| n.left).sum();
        let covered = rivals.iter().all(|(_, its)| its.len() == effects.len())
            && rivals.iter().map(|&&(i, _)| self.events[i].amount).sum::<u32>() <= left
            && !damage_may_change(cx);
        let mut sources: Vec<ObjectId> = Vec::new();
        for &&(i, _) in &rivals {
            if !sources.contains(&self.events[i].source) {
                sources.push(self.events[i].source);
            }
        }
        if covered || sources.len() < 2 {
            return Ok(at);
        }
        if cx.concessions_here() {
            return Err(Conceded);
        }
        let chooser = affected(cx, &Proposal::Damage(self.events[at]));
        let shields = Shields { by: effects[0].source, left, redirect: numbers.iter().all(|n| n.redirects) };
        let first = crate::ops::first_damage_source(cx, chooser, &shields, sources);
        Ok(rivals.iter().find(|&&&(i, _)| Some(self.events[i].source) == first).unwrap_or(&rivals[0]).0)
    }
}

/// The damage as the effect `c` would have it dealt, to somebody else (CR 614.9), where it redirects all it applies to each time
/// it does. None for a redirection of a number (`Numbered`), which leaves the rest, or of the next time, which takes the whole
/// event at once as it is.
fn redirects_all(cx: &Cx, c: Candidate, damage: &DamageEvent) -> Option<DamageEvent> {
    if let Origin::Granted(timestamp) = c.origin
        && granted(cx, timestamp).is_none_or(|(_, def)| def.counted || def.once)
    {
        return None;
    }
    let mut proposal = Proposal::Damage(*damage);
    reshape(cx, &c, &mut proposal);
    match proposal {
        Proposal::Damage(after) if after.target != damage.target => Some(after),
        _ => None,
    }
}

/// What comes next of the damage dealt at once to one player and theirs, where redirections of all of it are about it
/// (`redirection_first`).
struct RedirectionFirst {
    /// The damage it is about.
    at: usize,
    /// The effects that may come next. Of a question about the whole event some may not apply to the damage at `at` itself.
    found: Vec<Candidate>,
    /// The redirections of which the one chosen comes first wherever it applies. Empty where none is to be chosen.
    rivals: Vec<Candidate>,
}

/// All the damage dealt at once is one event, and its player chooses once which redirection of it comes first (CR 616.1): "all
/// damage that would be dealt at once to you and/or permanents you control is dealt to one of the chosen permanents of your
/// choice ... you can't split the damage between them" (Gideon's Sacrifice, 2019-05-03; Pariah, 2024-04-12). Where `found`, what
/// applies to the damage at `at`, has a redirection: the one the player has `chosen`, wherever it has yet to apply, else the
/// question, where the order of two of them matters. None where neither is so. `open` is the damage that isn't held back.
fn redirection_first(cx: &Cx, to: &Recipients, open: &[usize], chosen: &[(PlayerId, Candidate)], at: usize, found: &[Candidate]) -> Option<RedirectionFirst> {
    if open.len() < 2 || !found.iter().any(|&c| redirects_all(cx, c, &to.events[at]).is_some()) {
        return None;
    }
    let whose = |i: usize| affected(cx, &Proposal::Damage(to.events[i]));
    let player = whose(at);
    let met: Vec<(usize, Vec<Candidate>)> = open.iter()
        .filter(|&&i| whose(i) == player)
        .map(|&i| (i, formed_candidates(cx, to.parts, &to.grouped[i])))
        .collect();
    for &(_, first) in chosen.iter().filter(|&&(by, _)| by == player) {
        if let Some((i, its)) = met.iter().find(|(_, its)| its.contains(&first)) {
            let found = its.iter().copied().filter(|&c| c == first || redirects_all(cx, c, &to.events[*i]).is_none()).collect();
            return Some(RedirectionFirst { at: *i, found, rivals: Vec::new() });
        }
    }
    let ways: Vec<(usize, Candidate, DamageEvent)> = met.iter()
        .flat_map(|(i, its)| its.iter().filter_map(|&c| Some((*i, c, redirects_all(cx, c, &to.events[*i])?))))
        .collect();
    // Two redirections of the same damage, or one that is about what the other makes of other damage.
    let after = |i: usize, made: &DamageEvent, c: Candidate| {
        !eligibility(cx, to.parts, &to.grouped[i], (c.source, c.index, c.origin)).is_empty()
            && candidates(cx, &Proposal::Damage(*made), &[], None, [None; 8]).contains(&c)
    };
    let rival = |&(i, a, ref made): &(usize, Candidate, DamageEvent), &(j, b, ref other): &(usize, Candidate, DamageEvent)| {
        a != b && (i == j || after(i, made, b) || after(j, other, a))
    };
    let mut rivals: Vec<Candidate> = Vec::new();
    for way in &ways {
        if !rivals.contains(&way.1) && ways.iter().any(|w| rival(way, w)) {
            rivals.push(way.1);
        }
    }
    if !found.iter().any(|c| rivals.contains(c)) {
        return None;
    }
    let mut found = found.to_vec();
    found.extend(rivals.iter().filter(|c| !found.contains(c)).copied().collect::<Vec<_>>());
    Some(RedirectionFirst { at, found, rivals })
}

/// Damage that has come to a shield over several recipients in the order of its effects (CR 616.1), and waits there until
/// the shield's other damage has come to it too.
struct Met {
    scope: DamageScope,
    amount: u32,
    by: Candidate,
}

/// The shields of a number that reach several recipients of one damage event (`shield_over_several`). Their controller chooses
/// how much of the damage to each is prevented, "at the point at which the source would deal its damage" (CR 615.7, Refraction
/// Trap's ruling of 2010-03-01), of the amounts as the shield meets them: the effects that come before the shield on any of the
/// damage have applied by then, and those that come after have not. Empty in an event with no such shield.
#[derive(Default)]
struct DividedShields {
    met: Vec<Met>,
    /// Damage given less than the shield could have prevented of it. What the others then didn't take is its again
    /// (`reopen`): the shield prevents the next N damage, however it was divided.
    short: Vec<(DamageScope, Candidate)>,
}
impl DividedShields {
    /// Whether the damage at `at` is left as it is until a shield is divided: it waits for one itself, or it is another
    /// source's to a recipient that does, whose shields it meets in the order its player chose (CR 615.7).
    fn holds_back(&self, cx: &Cx, to: &Recipients, at: usize) -> bool {
        let scope = DamageScope::of(&to.events[at]);
        self.met.iter().any(|m| m.scope == scope)
            || self.met.iter().any(|m| m.scope.target == scope.target)
                && !self.met.iter().any(|m| m.scope.target == scope.target && to.meets(cx, at, m.by))
    }
    /// Forgets the damage that is no longer what came to its shield.
    fn refresh(&mut self, cx: &Cx, to: &Recipients) {
        self.met.retain(|m| {
            to.order.iter().any(|&i| DamageScope::of(&to.events[i]) == m.scope && to.events[i].amount == m.amount && to.meets(cx, i, m.by))
        });
    }
    /// A shield all of whose damage has come to it, or is held up at another.
    fn ready(&self, cx: &Cx, to: &Recipients) -> Option<Candidate> {
        self.met.iter().map(|m| m.by).find(|&by| {
            to.order.iter().all(|&i| {
                let scope = DamageScope::of(&to.events[i]);
                self.met.iter().any(|m| m.scope == scope) || !to.meets(cx, i, by)
            })
        })
    }
    /// The next damage the shield `by` prevents some of, and how much: asked for each recipient but the last, the permanents
    /// before the player, wherever more than one number is left to choose. None where a concession has changed who there is.
    fn divide(&mut self, cx: &mut Cx, to: &Recipients, by: Candidate) -> Option<(usize, u32)> {
        let (shield, Numbered { left, redirects, .. }) = shield_over_several(cx, by)?;
        let waits = |met: &[Met], i: usize| met.iter().position(|m| m.by == by && m.scope == DamageScope::of(&to.events[i]));
        let reached: Vec<(usize, u32)> = to.order.iter()
            .filter(|&&i| to.meets(cx, i, by))
            .map(|&i| {
                let part = aggregate(to.parts, &eligibility(cx, to.parts, &to.grouped[i], (by.source, by.index, by.origin))).event;
                (i, part_covered(cx, &shield, &part))
            })
            .collect();
        let &(at, amount) = reached.iter()
            .filter(|&&(i, _)| waits(&self.met, i).is_some())
            .min_by_key(|&&(i, _)| matches!(to.events[i].target, Target::Player(_)))?;
        let most = amount.min(left);
        // The others take what this damage is not given. What waits for another shield first may be less by the time it comes
        // to this one, and says nothing yet.
        let least = if reached.iter().all(|&(i, _)| waits(&self.met, i).is_some()) {
            let others: u32 = reached.iter().filter(|&&(i, _)| i != at).map(|&(_, n)| n).sum();
            (left - others.min(left)).min(most)
        } else {
            0
        };
        let share = if least == most {
            most
        } else {
            if cx.concessions_here() {
                return None;
            }
            // The question is about its recipient: `source` is the permanent, or the shield's own source for its controller.
            let (source, heading) = match to.events[at].target {
                Target::Object(permanent) if redirects => (permanent, "Redirect how much of the damage to this permanent? The rest is redirected from the other damage the effect covers"),
                _ if redirects => (shield.source, "Redirect how much of the damage to you? The rest is redirected from the other damage the effect covers"),
                Target::Object(permanent) => (permanent, "Prevent how much of the damage to this permanent? The rest of the shield is for the other damage it covers"),
                _ => (shield.source, "Prevent how much of the damage to you? The rest of the shield is for the other damage it covers"),
            };
            // Unanswered yet, the run goes on with the most and is replayed with the answer (`Cx::ask_core`).
            match cx.ask_told(shield.controller, RequestKind::ChooseNumber { source, least, most, heading }) {
                Ok(Answer::Announce(n)) => n,
                _ => most,
            }
        };
        let waiting = waits(&self.met, at)?;
        let Met { scope, .. } = self.met.remove(waiting);
        if share < most {
            self.short.push((scope, by));
        }
        Some((at, share))
    }
    /// Once nothing else applies: damage given less than its shield could have prevented meets it again where the shield has
    /// some left, the others having come to it with less than there was as it was divided. Whether any does.
    fn reopen(&mut self, cx: &Cx, parts: &mut [PendingDamage]) -> bool {
        let mut any = false;
        for (scope, by) in std::mem::take(&mut self.short) {
            if numbered_candidate(cx, by).is_none() {
                continue;
            }
            for p in parts.iter_mut().filter(|p| p.part.event.amount > 0 && DamageScope::of(&p.part.event) == scope) {
                p.applied.retain(|&a| a != (by.source, by.index, by.origin));
                any = true;
            }
        }
        any
    }
}
/// Whether what the damage would be dealt to has not left with a player who left the game (CR 800.4a).
fn there(cx: &Cx, d: &DamageEvent) -> bool {
    match d.target {
        Target::Player(p) => cx.s().in_game(p),
        Target::Object(id) => !cantrip_state::departed(cx.s(), id),
        _ => true,
    }
}
fn damage_event_inner(
    cx: &mut Cx,
    events: &[DamageEvent],
    shielded: &mut Vec<ObjectId>,
) -> Vec<DamagePart> {
    let mut parts: Vec<_> = events
        .iter()
        .enumerate()
        .map(|(i, &event)| {
            // A new native damage call is another event/time (615.10), even inside a replacement callback.
            // True replacement ancestor opportunities still inherit (614.5); prevention opportunities do not.
            let applied = cx
                .lineage
                .iter()
                .copied()
                .filter(|a| !is_prevention(a.2))
                .collect();
            PendingDamage {
                part: DamagePart::original(event, i),
                applied,
            }
        })
        .collect();
    let mut plan: Option<DamagePlan> = None;
    let mut divided = DividedShields::default();
    // The redirections players have chosen to come first on all the damage dealt them and theirs (`redirection_first`).
    let mut first_sent: Vec<(PlayerId, Candidate)> = Vec::new();
    // The recipients whose numbered effects have taken some of one source's damage and left some they might take, each with
    // the damage chosen to be next (CR 615.7): it is chosen anew for each such effect (Outrider en-Kor's ruling of 2021-03-19),
    // so the order of the plan isn't theirs any more.
    let mut turns: Vec<(Target, Option<DamageScope>)> = Vec::new();
    loop {
        for p in &mut parts {
            if let Some(&id) = shielded
                .iter()
                .find(|&&id| p.part.event.target == Target::Object(id))
            {
                p.part.event.shielded = Some(id);
            }
        }
        let grouped = groups(&parts);
        let events: Vec<_> = grouped.iter().map(|g| aggregate(&parts, g).event).collect();
        if plan.as_ref().is_none_or(|p| !p.valid(cx, &events)) {
            plan = Some(DamagePlan::new(cx, &events));
        }
        let Some(current) = plan.as_mut() else { break };
        let order: Vec<_> = current
            .order
            .iter()
            .filter_map(|scope| events.iter().position(|e| DamageScope::of(e) == *scope))
            .collect();
        let mut choice = None;
        let mut unasked = false;
        let mut sourced = false;
        let mut dividing = None;
        if !divided.met.is_empty() {
            let to = Recipients { parts: &parts, grouped: &grouped, events: &events, order: &order };
            divided.refresh(cx, &to);
            dividing = divided.ready(cx, &to);
        }
        for (n, &first) in order.iter().enumerate() {
            if dividing.is_some() {
                break;
            }
            let to = Recipients { parts: &parts, grouped: &grouped, events: &events, order: &order };
            if !divided.met.is_empty() && divided.holds_back(cx, &to, first) {
                continue;
            }
            let mut at = first;
            let mut found = formed_candidates(cx, &parts, &grouped[at]);
            if !found.is_empty() {
                // Where somebody is about to be asked, a player earlier in turn order with a choice to make about other damage
                // of the event makes it first (CR 101.4, 616.1) - about what is dealt them or theirs, or about an effect of
                // theirs they may take on whoever's damage. A player's own choices stay in the order of the plan.
                let asks = |at: usize, found: &[Candidate]| {
                    current.unsourced(cx, &events[at])
                        .or_else(|| {
                            let unchosen = turns.iter().any(|&(to, next)| to == events[at].target && next.is_none());
                            (unchosen && found.iter().any(|&c| numbered_candidate(cx, c).is_some())).then(|| affected(cx, &Proposal::Damage(events[at])))
                        })
                        .or_else(|| asked_of(cx, &parts, &grouped[at], &events[at], found))
                        .or_else(|| found.iter().find_map(|&c| to.divider(cx, at, c)))
                };
                if order.len() > n + 1
                    && let Some(asked) = asks(at, &found)
                {
                    let mut turn = turns_away(cx, asked);
                    for &later in &order[n + 1..] {
                        if turn == 0 {
                            break;
                        }
                        if !divided.met.is_empty() && divided.holds_back(cx, &to, later) {
                            continue;
                        }
                        let its = formed_candidates(cx, &parts, &grouped[later]);
                        if !its.is_empty()
                            && let Some(asked) = asks(later, &its)
                            && turns_away(cx, asked) < turn
                        {
                            turn = turns_away(cx, asked);
                            (at, found) = (later, its);
                        }
                    }
                }
                let taking_turns = turns.iter().position(|&(to, _)| to == events[at].target);
                if let Some(turn) = taking_turns
                    && current.unsourced(cx, &events[at]).is_none()
                    && found.iter().any(|&c| numbered_candidate(cx, c).is_some())
                {
                    let next = turns[turn].1.and_then(|next| order.iter().copied().find(|&i| DamageScope::of(&events[i]) == next));
                    match next.filter(|&i| !to.numbered_at(cx, i).is_empty()) {
                        Some(i) if i != at => (at, found) = (i, formed_candidates(cx, &parts, &grouped[i])),
                        Some(_) => {}
                        None => {
                            match to.next_source(cx, at) {
                                Ok(next) => turns[turn].1 = Some(DamageScope::of(&events[next])),
                                Err(Conceded) => unasked = true,
                            }
                            sourced = !unasked;
                            break;
                        }
                    }
                }
                let open: Vec<usize> = order.iter().copied().filter(|&i| divided.met.is_empty() || !divided.holds_back(cx, &to, i)).collect();
                let mut rivals = Vec::new();
                if let Some(first) = redirection_first(cx, &to, &open, &first_sent, at, &found) {
                    (at, found, rivals) = (first.at, first.found, first.rivals);
                }
                if let Some(player) = current.unsourced(cx, &events[at]) {
                    // Damage no such effect has yet to apply to is no choice, nor what is chosen for each effect anew.
                    let mut choices = events.clone();
                    for (i, d) in choices.iter_mut().enumerate() {
                        if turns.iter().any(|&(to, _)| to == d.target) || to.numbered_at(cx, i).is_empty() {
                            d.amount = 0;
                        }
                    }
                    current.order_sources(cx, &choices, player);
                    sourced = true;
                    break;
                }
                if taking_turns.is_none() && !current.established.contains(&DamageScope::of(&events[at])) {
                    unasked = true;
                    break;
                }
                let group = &grouped[at];
                let proposal = Proposal::Damage(events[at]);
                let pick = if orders_damage(cx, &parts, &events[at], &found) {
                    let alike = |cx: &Cx, a: Candidate, b: Candidate| alike_on(cx, &parts, group, a, b);
                    cx.instruction(
                        |cx| cx.own_text(false, |cx| choose_among(cx, &proposal, &found, std::slice::from_ref(&proposal), &alike)),
                        |_| true,
                    )
                } else {
                    Some(0)
                };
                let Some(pick) = pick else {
                    // A concession changed the participants while choosing. Rebuild the event's APNAP plan.
                    unasked = true;
                    break;
                };
                if rivals.contains(&found[pick]) {
                    first_sent.push((affected(cx, &proposal), found[pick]));
                    // It comes first on the damage it is about, which may be other damage than this.
                    if !to.meets(cx, at, found[pick]) {
                        sourced = true;
                        break;
                    }
                }
                if to.divider(cx, at, found[pick]).is_some() {
                    // It waits at the shield while the shield's other damage comes to it.
                    divided.met.push(Met { scope: DamageScope::of(&events[at]), amount: events[at].amount, by: found[pick] });
                    sourced = true;
                    break;
                }
                choice = Some((group.clone(), found[pick]));
                break;
            }
            let group = &grouped[at];
            if events[at].amount > 0
                && let Some(&(by, quality)) = crate::ops::protections_prevent(
                    cx,
                    events[at].source,
                    events[at].target,
                    events[at].combat,
                )
                .first()
            {
                let mut result = aggregate(&parts, group);
                prevent(cx, &mut result.event, events[at].amount, (by, 0, Origin::Protection(quality)));
                resize_selected(&mut parts, group, i64::from(result.event.amount));
            }
        }
        if sourced {
            continue;
        }
        if unasked {
            plan = Some(DamagePlan::new(cx, &events));
            continue;
        }
        if choice.is_none()
            && let Some(by) = dividing.or_else(|| divided.met.first().map(|m| m.by))
        {
            let to = Recipients { parts: &parts, grouped: &grouped, events: &events, order: &order };
            let Some((at, share)) = divided.divide(cx, &to, by) else {
                plan = None;
                continue;
            };
            if let Some(context) = cx.damage.as_mut() {
                context.share = Some(share);
            }
            choice = Some((grouped[at].clone(), by));
        }
        let Some((group, candidate)) = choice else {
            if divided.reopen(cx, &mut parts) {
                continue;
            }
            break;
        };
        let key = (candidate.source, candidate.index, candidate.origin);
        if candidate_optional(cx, candidate) && cx.concessions_here() {
            plan = None;
            continue;
        }
        if numbered_candidate(cx, candidate).is_some()
            && cx.damage.as_ref().is_none_or(|c| c.share.is_none())
            && let Some(at) = grouped.iter().position(|g| *g == group)
            && order.iter().any(|&i| i != at && events[i].target == events[at].target)
        {
            let to = Recipients { parts: &parts, grouped: &grouped, events: &events, order: &order };
            let Ok(share) = to.share_of_source(cx, at, candidate) else {
                plan = None;
                continue;
            };
            let scope = DamageScope::of(&events[at]);
            if let Some(share) = share {
                if share < to.covered(cx, at, candidate) {
                    divided.short.push((scope, candidate));
                }
                if let Some(context) = cx.damage.as_mut() {
                    context.share = Some(share);
                }
            }
            // Some of it is left where this effect, or the player, has not taken it all: what comes next is chosen then.
            let taken = share.or_else(|| Some(numbered_candidate(cx, candidate)?.1.left)).unwrap_or(0);
            if let Some(turn) = turns.iter_mut().find(|(to, _)| *to == scope.target) {
                turn.1 = None;
            } else if taken < events[at].amount {
                turns.push((scope.target, None));
            }
        }
        if let Origin::Granted(timestamp) = candidate.origin
            && granted(cx, timestamp).is_some_and(|(_, d)| d.once)
        {
            let Some((&effect, def)) = granted(cx, timestamp) else { break };
            // Eligibility is captured for the whole once-only event before it changes any original assignment.
            let snapshots: Vec<_> = groups(&parts)
                .iter()
                .filter(|g| formed_candidates(cx, &parts, g).contains(&candidate))
                .map(|g| eligibility(cx, &parts, g, key))
                .collect();
            // A once-only effect takes the whole event (CR 614.1a): it is about one damage only when the event is one.
            let about = match snapshots.as_slice() {
                [one] => Some(Proposal::Damage(aggregate(&parts, one).event)),
                _ => None,
            };
            if def.optional.is_some_and(|q| !takes(cx, effect.controller, candidate.source, q, about.as_ref())) {
                for selected in snapshots {
                    for i in selected { if !parts[i].applied.contains(&key) { parts[i].applied.push(key); } }
                }
                continue;
            }
            let mut took = false;
            for selected in snapshots {
                let before = aggregate(&parts, &selected).event;
                let mut proposal = Proposal::Damage(before);
                let mut lineage = ancestors(&parts, &selected, key);
                lineage.push(key);
                let outer = std::mem::replace(&mut cx.lineage, lineage.clone());
                let mut added = Vec::new();
                took |= cx.instruction(
                    |cx| {
                        cx.own_text(false, |cx| {
                            apply_granted(
                                cx,
                                &mut proposal,
                                candidate.source,
                                effect,
                                def,
                                &lineage,
                                false,
                                &mut added,
                            )
                        })
                    },
                    |_| true,
                );
                cx.lineage = outer;
                let after = match proposal { Proposal::Damage(after) => after, _ => before };
                if let Some(id) = after.shielded
                    && !shielded.contains(&id)
                {
                    shielded.push(id);
                }
                distribute(&mut parts, &selected, after, added, lineage, key);
            }
            if took {
                used_up(cx, timestamp);
            }
        } else {
            let selected = eligibility(cx, &parts, &group, key);
            let before = aggregate(&parts, &selected).event;
            let mut proposal = Proposal::Damage(before);
            let outer = std::mem::replace(&mut cx.lineage, ancestors(&parts, &selected, key));
            let progress = cx.instruction(
                |cx| {
                    cx.own_text(false, |cx| {
                        apply_each(cx, &mut proposal, None, None, true, Some(candidate), &mut [None; 8], None)
                    })
                },
                |_| true,
            );
            cx.lineage = outer;
            let after = match proposal { Proposal::Damage(after) => after, _ => before };
            if let Some(id) = after.shielded
                && !shielded.contains(&id)
            {
                shielded.push(id);
            }
            match progress {
                Some(DamageProgress::Expanded { added, applied }) => distribute(&mut parts, &selected, after, added, applied, key),
                // It no longer applied to its part: it has had its opportunity there (CR 614.5), and does nothing.
                None => {
                    let marked = if selected.is_empty() { &group } else { &selected };
                    for &i in marked {
                        if !parts[i].applied.contains(&key) {
                            parts[i].applied.push(key);
                        }
                    }
                }
            }
            // The damage already dealt where the redirection chosen first sends the rest is part of the same event, and has had it.
            if first_sent.iter().any(|&(_, c)| c == candidate) {
                for p in parts.iter_mut().filter(|p| p.part.event.target == after.target && !p.applied.contains(&key)) {
                    p.applied.push(key);
                }
            }
        }
    }
    finish_damage(&parts)
}

/// Forms replacement-introduced damage atomically (120.4b-d), retaining per-effect original lineage (614.5) and the
/// distinct source-event allowance of specific static prevention (615.10). Final records alone coalesce for triggers.
pub(crate) fn damage_event(
    cx: &mut Cx,
    events: &[DamageEvent],
    shielded: &mut Vec<ObjectId>,
) -> Vec<DamagePart> {
    if !possible(cx, None)
        && events
            .iter()
            .all(|d| shield_damage_applies(cx, d).is_none())
        // Two protections may be ordered on several sources' damage where that shows (`tells_effects_apart`).
        && (events.len() == 1 || !crate::settle::listened(cx, &cx.cards().damage_prevented))
    {
        let parts: Vec<_> = events
            .iter()
            .enumerate()
            .map(|(i, &e)| PendingDamage {
                part: DamagePart::original(e, i),
                applied: Vec::new(),
            })
            .collect();
        let mut out = finish_damage(&parts);
        for p in &mut out {
            let d = p.event;
            if d.amount > 0
                && let Some(&(by, quality)) = crate::ops::protections_prevent(cx, d.source, d.target, d.combat).first()
            {
                prevent(cx, &mut p.event, d.amount, (by, 0, Origin::Protection(quality)));
                p.resize(i64::from(p.event.amount));
            }
        }
        return out;
    }
    let saved = cx.damage.take();
    let lineage = cx.lineage.clone();
    cx.damage = Some(Box::default());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        damage_event_inner(cx, events, shielded)
    }));
    cx.damage = saved;
    if result.is_err() {
        cx.lineage = lineage;
    }
    match result {
        Ok(parts) => parts,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

/// Life `player` is about to gain (`amount` above zero) or lose (below zero) (CR 119.3, 614.1a): what remains of it once
/// every effect has applied, in the order the player chooses (CR 616.1), each judged again on the event as the one
/// before it left it (CR 616.1f), so a gain turned into a loss meets the effects on losing life. Zero is no event
/// (CR 119.10). `paid`: it is life the player pays (CR 119.4, `LifeChange::paid`); any other is the effect of the spell or
/// ability under way, if there is one (`LifeChange::by`).
pub fn life_change(cx: &mut Cx, player: PlayerId, amount: i32, paid: bool) -> i32 {
    if !possible(cx, None) {
        return amount;
    }
    let mut proposal = Proposal::LifeChange(if paid {
        LifeChange::paying(player, amount)
    } else {
        LifeChange { by: cx.effect_controller(), ..LifeChange::of(player, amount) }
    });
    apply(cx, &mut proposal);
    match proposal {
        Proposal::LifeChange(l) => l.amount,
        _ => unreachable!("an effect cannot change the kind of the event"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;
    use cantrip_state::{Frame, FrameKind};

    const ME: PlayerId = PlayerId(0);

    fn you_would_draw(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
        matches!(proposal, Proposal::Draw(d) if d.player == asker.controller)
    }

    fn instead(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
        if let Proposal::Draw(d) = proposal {
            d.replaced = true;
        }
    }

    fn draw_two(g: &mut dyn cantrip_api::Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
        g.draw(asker.controller, 2);
        Vec::new()
    }

    fn gain_one(g: &mut dyn cantrip_api::Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
        g.gain_life(asker.controller, 1);
        Vec::new()
    }

    /// "Each player can't draw more than one card each turn."
    fn one_each_turn(q: &dyn Query, _: &Asker, player: PlayerId, n: u32) -> bool {
        q.history().drawn(player) as u32 + n > 1
    }

    static FILLER: CardDef = CardDef { name: "Filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
    /// "If you would draw a card, draw two cards instead."
    static DOUBLER: CardDef = CardDef {
        name: "Doubler",
        types: TypeSet::of(&[CardType::Enchantment]),
        replacements: &[replacement(ReplacementKind::Draw, you_would_draw, instead, "draws two cards instead").draws(2)],
        ..CardDef::BLANK
    };
    /// "If you would draw a card, you gain 1 life instead."
    static GAINER: CardDef = CardDef {
        name: "Gainer",
        types: TypeSet::of(&[CardType::Enchantment]),
        replacements: &[replacement(ReplacementKind::Draw, you_would_draw, instead, "gains 1 life instead").then(gain_one)],
        ..CardDef::BLANK
    };
    static ASK: Question = Question::new("Gain", "gain 1 life instead?", "", "Gain", "Draw");
    /// "If you would draw a card, you may gain 1 life instead", functioning in its owner's graveyard alone, as dredge does.
    static GRAVE_GAINER: CardDef = CardDef {
        name: "Grave Gainer",
        types: TypeSet::of(&[CardType::Creature]),
        replacements: &[replacement(ReplacementKind::Draw, you_would_draw, instead, "may gain 1 life instead")
            .then(gain_one)
            .optional(&ASK)
            .in_graveyard()],
        ..CardDef::BLANK
    };
    /// An emblem's "If you would draw a card, you gain 1 life instead."
    static GAINER_EMBLEM: CardDef = CardDef {
        name: "Gainer emblem",
        has_cost: false,
        replacements: &[replacement(ReplacementKind::Draw, you_would_draw, instead, "gains 1 life instead").then(gain_one)],
        ..CardDef::BLANK
    };
    fn an_opponent_would_draw(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
        matches!(proposal, Proposal::Draw(d) if d.player != asker.controller)
    }
    static SKIP: Question = Question::new("Skip", "have that draw not happen?", "", "Skip", "Let it");
    /// "If an opponent would draw a card, you may have them draw nothing instead."
    static DENIER: CardDef = CardDef {
        name: "Denier",
        types: TypeSet::of(&[CardType::Enchantment]),
        replacements: &[replacement(ReplacementKind::Draw, an_opponent_would_draw, instead, "draws nothing instead").optional(&SKIP)],
        ..CardDef::BLANK
    };
    fn any_draw(_: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
        matches!(p, Proposal::Draw(_))
    }
    fn skip_draw(q: &dyn Query, asker: &Asker, _: ObjectId, p: &mut Proposal) {
        instead(q, asker, p);
    }
    static LASTING_DENIER: CardDef = CardDef {
        name: "Lasting optional replacement probe",
        types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Draw, any_draw, skip_draw, "skip the draw").optional(&SKIP)],
        ..CardDef::BLANK
    };
    static LASTING_ONCE: CardDef = CardDef {
        name: "Lasting once optional probe",
        types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Draw, any_draw, skip_draw, "skip the next draw").optional(&SKIP).once()],
        ..CardDef::BLANK
    };
    fn captured_applies(q: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
        q.replacement_value() > 0 && matches!(p, Proposal::Draw(_))
    }
    fn captured_then(g: &mut dyn cantrip_api::Game, a: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
        let value = g.replacement_value();
        g.gain_life(a.controller, value as i32);
        Vec::new()
    }
    static CAPTURE: CardDef = CardDef {
        name: "Captured value probe", types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Draw, captured_applies, skip_draw, "gain captured life").then(captured_then).show_captured_value().once()],
        ..CardDef::BLANK
    };
    #[test]
    fn captured_effects_keep_independent_values_through_consumption_and_clone() {
        for (choice, first, second) in [(0, 21, 24), (1, 23, 24)] {
            let mut g = game(&[(&CAPTURE, Zone::BATTLEFIELD)], vec![Answer::Index(choice)]);
            let source = g.state.battlefield()[0];
            let card = g.cards.id_of(&CAPTURE);
            let frame = g.state.agenda.len() - 1;
            let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            for value in [1, 3] {
                cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value, player: None }, Duration::EndOfTurn);
            }
            let mut copied = g.clone();
            let before = g.state.clone();
            let mark = g.state.mark();
            let log = g.log.len();
            assert_eq!(draw(&mut g, 1).2, first);
            let after = g.state.clone();
            g.state.rollback(mark);
            g.log.truncate(log);
            assert!(g.state == before);
            assert_eq!(draw(&mut g, 1).2, first);
            assert!(g.state == after);
            assert_eq!(draw(&mut copied, 1).2, first);
            assert_eq!(draw(&mut g, 1).2, second);
            assert_eq!(draw(&mut copied, 1).2, second);
        }
    }
    #[test]
    fn captured_order_prompt_identifies_each_public_value() {
        let mut g = game(&[(&CAPTURE, Zone::BATTLEFIELD)], vec![]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&CAPTURE);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        for value in [1, 3] {
            cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value, player: None }, Duration::EndOfTurn);
        }
        crate::ops::draw_cards(&mut cx, ME, 1);
        let request = cx.s().agenda[frame].pending.as_ref().expect("replacement choice");
        let RequestKind::ChooseReplacement { sources, hints, .. } = &request.kind else { panic!("replacement choice") };
        assert_eq!(sources, &[source, source]);
        assert_eq!(hints.iter().map(|s| s.as_ref()).collect::<Vec<_>>(), ["gain captured life (value: 1)", "gain captured life (value: 3)"]);
    }
    static PRIVATE: CardDef = CardDef {
        name: "Private capture probe", types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Draw, captured_applies, skip_draw, "gain captured life").then(captured_then).once()],
        ..CardDef::BLANK
    };
    #[test]
    fn captured_order_prompt_keeps_unmarked_values_private() {
        let mut g = game(&[(&PRIVATE, Zone::BATTLEFIELD)], vec![]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&PRIVATE);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        for value in [1, 3] {
            cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value, player: None }, Duration::EndOfTurn);
        }
        crate::ops::draw_cards(&mut cx, ME, 1);
        let request = cx.s().agenda[frame].pending.as_ref().expect("replacement choice");
        let RequestKind::ChooseReplacement { hints, .. } = &request.kind else { panic!("replacement choice") };
        assert_eq!(hints.iter().map(|s| s.as_ref()).collect::<Vec<_>>(), ["gain captured life", "gain captured life"]);
    }
    fn captured_choice_then(g: &mut dyn cantrip_api::Game, a: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
        let value = g.replacement_value();
        if let Ok(Answer::Yes) = g.ask(a.controller, RequestKind::May { source: a.source, purpose: Purpose::Ask(&SKIP) }) {
            g.gain_life(a.controller, value as i32);
        }
        Vec::new()
    }
    static CAPTURE_CHOICE: CardDef = CardDef {
        name: "Captured choice probe", types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Draw, captured_applies, skip_draw, "choose captured life").then(captured_choice_then).once()],
        ..CardDef::BLANK
    };
    #[test]
    fn captured_value_survives_choice_suspension_and_replay() {
        let mut g = game(&[(&CAPTURE_CHOICE, Zone::BATTLEFIELD)], vec![]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&CAPTURE_CHOICE);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 3, player: None }, Duration::EndOfTurn);
        let mark = g.state.mark();
        let log = g.log.len();
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::ops::draw_cards(&mut cx, ME, 1);
        assert!(cx.s().agenda[frame].pending.is_some());
        g.state.rollback(mark);
        g.log.truncate(log);
        let mut no = g.clone();
        g.state.update_frame(frame, |f| f.answers.push((None, Answer::Yes)));
        no.state.update_frame(frame, |f| f.answers.push((None, Answer::No)));
        assert_eq!(draw(&mut g, 1).2, 23);
        assert_eq!(draw(&mut no, 1).2, 20);
        assert!(!g.state.effects.iter().any(|e| matches!(e.kind, EffectKind::ReplacementRule { .. })));
        assert!(!no.state.effects.iter().any(|e| matches!(e.kind, EffectKind::ReplacementRule { .. })));
    }
    fn captured_nested_then(g: &mut dyn cantrip_api::Game, a: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
        let value = g.replacement_value();
        g.gain_life(a.controller, value as i32);
        g.draw(a.controller, 1);
        Vec::new()
    }
    static CAPTURE_NESTED: CardDef = CardDef {
        name: "Nested captured value probe", types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Draw, captured_applies, skip_draw, "gain life and draw").then(captured_nested_then).once()],
        ..CardDef::BLANK
    };
    #[test]
    fn captured_once_effects_survive_source_departure_and_apply_to_nested_draw() {
        for choice in [0, 1] {
            let mut g = game(&[(&CAPTURE_NESTED, Zone::BATTLEFIELD)], vec![Answer::Index(choice)]);
            let source = g.state.battlefield()[0];
            let card = g.cards.id_of(&CAPTURE_NESTED);
            let frame = g.state.agenda.len() - 1;
            let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            for value in [1, 3] {
                cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value, player: None }, Duration::EndOfTurn);
            }
            cx.st().update_obj(source, |o| o.controller = PlayerId(1));
            cantrip_api::Game::exile(&mut cx, source);
            assert_eq!(draw(&mut g, 1), (8, 9, 24));
            assert!(!g.state.effects.iter().any(|e| matches!(e.kind, EffectKind::ReplacementRule { .. })));
        }
    }
    fn captured_mana_applies(q: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
        q.replacement_value() > 0 && matches!(p, Proposal::ManaProduction(_))
    }
    fn captured_mana_apply(q: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
        if let Proposal::ManaProduction(m) = p { m.mana.0[Mana::G as usize] = q.replacement_value(); }
    }
    static CAPTURE_MANA: CardDef = CardDef {
        name: "Captured mana probe", types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::ManaProduction, captured_mana_applies, captured_mana_apply, "captured mana")],
        ..CardDef::BLANK
    };
    #[test]
    fn captured_value_is_used_in_hypothetical_and_actual_mana() {
        let mut g = game(&[(&CAPTURE_MANA, Zone::BATTLEFIELD)], vec![]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&CAPTURE_MANA);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 3, player: None }, Duration::EndOfTurn);
        let mut mana = ManaPool::default();
        mana.0[Mana::G as usize] = 1;
        let production = ManaProduction { permanent: source, player: ME, to: ME, mana, restriction: None, lasts: ManaLasts::Step, tapped: true };
        let outcomes = mana_outcomes(&cx, production);
        assert_eq!(outcomes.len(), 1);
        assert_eq!(outcomes[0].mana.get(Mana::G), 3);
        assert_eq!(mana_production(&mut cx, production).mana.get(Mana::G), 3);
    }
    fn captured_damage_applies(q: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
        matches!(p, Proposal::Damage(d) if d.target == Target::Player(ME) && d.amount > q.replacement_value())
    }
    fn captured_damage_apply(q: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
        if let Proposal::Damage(d) = p { d.amount -= q.replacement_value(); }
    }
    fn captured_damage_components(q: &dyn Query, _: &Asker, _: ObjectId, _: &DamageEvent, _: &DamageEvent) -> Vec<DamageComponent> {
        vec![DamageComponent::Redirected { target: Target::Player(PlayerId(1)), amount: q.replacement_value() }]
    }
    static CAPTURE_DAMAGE: CardDef = CardDef {
        name: "Captured damage probe", types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Damage, captured_damage_applies, captured_damage_apply, "redirect captured damage").with_damage(captured_damage_components).optional(&SKIP)],
        ..CardDef::BLANK
    };
    #[test]
    fn captured_damage_is_used_in_preview_and_application() {
        let mut g = game(&[(&CAPTURE_DAMAGE, Zone::BATTLEFIELD)], vec![Answer::Yes]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&CAPTURE_DAMAGE);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 3, player: None }, Duration::EndOfTurn);
        let event = DamageEvent { source, target: Target::Player(ME), amount: 5, combat: false, heal_marked: false, shielded: None };
        let parts = damage_event(&mut cx, &[event], &mut Vec::new());
        assert!(cx.s().agenda[frame].pending.is_none());
        assert!(parts.iter().any(|p| p.event.target == Target::Player(ME) && p.event.amount == 2));
        assert!(parts.iter().any(|p| p.event.target == Target::Player(PlayerId(1)) && p.event.amount == 3));
    }
    fn named_player_damage_applies(q: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
        matches!(p, Proposal::Damage(d) if q.replacement_player().is_some_and(|named| d.target == Target::Player(named)))
    }
    fn named_player_damage_apply(_: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
        if let Proposal::Damage(d) = p { d.amount *= 2; }
    }
    static NAMED_PLAYER: CardDef = CardDef {
        name: "Named player probe", types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Damage, named_player_damage_applies, named_player_damage_apply, "double damage to the named player")],
        ..CardDef::BLANK
    };
    #[test]
    fn a_replacement_rule_applies_to_the_player_it_names() {
        let mut g = game(&[(&NAMED_PLAYER, Zone::BATTLEFIELD)], vec![]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&NAMED_PLAYER);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let damage = |cx: &mut Cx, to: PlayerId| {
            let event = DamageEvent { source, target: Target::Player(to), amount: 2, combat: false, heal_marked: false, shielded: None };
            damage_event(cx, &[event], &mut Vec::new()).iter().map(|p| p.event.amount).sum::<u32>()
        };
        assert_eq!(damage(&mut cx, PlayerId(1)), 2, "no effect names a player yet");
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: Some(PlayerId(1)) }, Duration::EndOfTurn);
        assert_eq!(damage(&mut cx, PlayerId(1)), 4, "the named player's damage is doubled");
        assert_eq!(damage(&mut cx, ME), 2, "another player's is not");
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: Some(ME) }, Duration::EndOfTurn);
        assert_eq!(damage(&mut cx, ME), 4, "a second effect names its own player");
        assert_eq!(damage(&mut cx, PlayerId(1)), 4, "the second effect names another player, so only the first applies");
    }
    fn named_player_loses_life(g: &mut dyn cantrip_api::Game, _: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
        if let Some(named) = g.replacement_player() {
            g.lose_life(named, 3);
        }
        Vec::new()
    }
    fn your_draw(_: &dyn Query, a: &Asker, _: ObjectId, p: &Proposal) -> bool {
        matches!(p, Proposal::Draw(d) if d.player == a.controller)
    }
    static NAMED_THEN: CardDef = CardDef {
        name: "Named player follow-up probe", types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::Draw, your_draw, skip_draw, "the named player loses 3 life").then(named_player_loses_life).once()],
        ..CardDef::BLANK
    };
    /// What a replacement rule does besides (`then`) reads the player it names as its `applies` does, each effect its own.
    #[test]
    fn a_replacement_rules_follow_up_reads_the_player_it_names() {
        let mut g = game(&[(&NAMED_THEN, Zone::BATTLEFIELD)], vec![Answer::Index(1)]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&NAMED_THEN);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        for named in [ME, PlayerId(1)] {
            cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: Some(named) }, Duration::EndOfTurn);
        }
        assert_eq!(cx.replacement_player(), None, "no effect's follow-up is running");
        let life = |g: &crate::Game| [ME, PlayerId(1)].map(|p| g.state.player(p).life);
        assert_eq!(life(&g), [20, 20]);
        draw(&mut g, 1);
        assert_eq!(life(&g), [20, 17], "the second effect was chosen, which names the opponent");
        draw(&mut g, 1);
        assert_eq!(life(&g), [17, 17], "the first is left, which names the drawing player");
    }
    fn any_mana(_: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
        matches!(p, Proposal::ManaProduction(_))
    }
    fn red_mana(_: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
        if let Proposal::ManaProduction(m) = p {
            m.mana = ManaPool::default();
            m.mana.0[Mana::R as usize] = 1;
        }
    }
    static LASTING_MANA: CardDef = CardDef {
        name: "Lasting optional mana probe",
        types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::ManaProduction, any_mana, red_mana, "produce red instead").optional(&SKIP)],
        ..CardDef::BLANK
    };
    fn damage_to_me(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
        matches!(p, Proposal::Damage(d) if d.target == Target::Player(ME) && d.amount > 0)
    }
    fn no_damage(_: &dyn Query, _: &Asker, p: &mut Proposal) {
        if let Proposal::Damage(d) = p { d.amount = 0; }
    }
    fn lasting_damage_to_me(q: &dyn Query, a: &Asker, _: ObjectId, p: &Proposal) -> bool { damage_to_me(q, a, p) }
    fn lasting_redirect(_: &dyn Query, a: &Asker, _: ObjectId, p: &mut Proposal) {
        if let Proposal::Damage(d) = p { d.target = Target::Player(a.controller); }
    }
    static PRINTED_DAMAGE: CardDef = CardDef {
        name: "Competing damage probe",
        replacements: &[replacement(ReplacementKind::Damage, damage_to_me, no_damage, "deal no damage")],
        ..CardDef::BLANK
    };
    static LASTING_DAMAGE: CardDef = CardDef {
        name: "Lasting optional damage probe",
        granted_replacements: &[granted_replacement(ReplacementKind::Damage, lasting_damage_to_me, lasting_redirect, "redirect damage").optional(&SKIP)],
        ..CardDef::BLANK
    };
    static ONCE_DAMAGE: CardDef = CardDef {
        name: "Once optional damage probe",
        granted_replacements: &[granted_replacement(ReplacementKind::Damage, lasting_damage_to_me, lasting_redirect, "redirect next damage").optional(&SKIP).once()],
        ..CardDef::BLANK
    };
    fn partial_rewrite(_: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
        if let Proposal::Damage(d) = p { d.amount = d.amount.saturating_sub(1); }
    }
    fn partial_to_departed(_: &dyn Query, _: &Asker, _: ObjectId, _: &DamageEvent, _: &DamageEvent) -> Vec<DamageComponent> {
        vec![DamageComponent::Redirected { target: Target::Player(PlayerId(1)), amount: 1 }]
    }
    static PARTIAL_OPTIONAL: CardDef = CardDef {
        name: "Optional partial redirection probe",
        granted_replacements: &[granted_replacement(ReplacementKind::Damage, lasting_damage_to_me, partial_rewrite, "redirect one")
            .with_damage(partial_to_departed).optional(&SKIP)],
        ..CardDef::BLANK
    };
    fn any_tokens(_: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
        matches!(p, Proposal::TokenCreation(_))
    }
    fn twice_as_many(_: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
        if let Proposal::TokenCreation(t) = p { t.count *= 2; }
    }
    static LASTING_TOKENS: CardDef = CardDef {
        name: "Lasting optional token probe",
        types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[granted_replacement(ReplacementKind::TokenCreation, any_tokens, twice_as_many, "twice that many").optional(&SKIP)],
        ..CardDef::BLANK
    };
    fn goes_to_the_graveyard(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
        matches!(proposal, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Graveyard))
    }
    fn nothing_changes(_: &dyn Query, _: &Asker, _: &mut Proposal) {}
    /// A replacement effect of something else than draws, as Rest in Peace's.
    static PEACE: CardDef = CardDef {
        name: "Peace",
        types: TypeSet::of(&[CardType::Enchantment]),
        replacements: &[replacement(ReplacementKind::ZoneChange, goes_to_the_graveyard, nothing_changes, "changes nothing")],
        ..CardDef::BLANK
    };
    static LIMITER: CardDef =
        CardDef { name: "Limiter", types: TypeSet::of(&[CardType::Enchantment]), cant_draw: &[one_each_turn], ..CardDef::BLANK };

    fn your_draw_instruction(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
        matches!(proposal, Proposal::DrawInstruction(d) if d.player == asker.controller && d.count > 0)
    }
    fn one_more_draw(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
        if let Proposal::DrawInstruction(d) = proposal { d.count += 1; }
    }
    static COUNT_BOOSTER: CardDef = CardDef {
        name: "Draw receipt count booster",
        replacements: &[replacement(ReplacementKind::DrawInstruction, your_draw_instruction, one_more_draw, "draws one more")],
        ..DOUBLER
    };
    static COUNT_SAME: CardDef = CardDef {
        name: "Draw receipt unchanged count",
        replacements: &[replacement(ReplacementKind::DrawInstruction, your_draw_instruction, nothing_changes, "draws the same number instead")],
        ..DOUBLER
    };
    static COUNT_OPTIONAL: CardDef = CardDef {
        name: "Draw receipt optional count",
        replacements: &[replacement(ReplacementKind::DrawInstruction, your_draw_instruction, one_more_draw, "may draw one more").optional(&ASK)],
        ..DOUBLER
    };
    fn first_draw(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
        you_would_draw(q, asker, proposal) && q.history().drawn(asker.controller) == 0
    }
    fn you_would_draw_two_or_more(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
        matches!(proposal, Proposal::DrawInstruction(d) if d.player == asker.controller && d.count >= 2)
    }
    fn none_of_them(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
        if let Proposal::DrawInstruction(d) = proposal { d.count = 0; }
    }
    fn gain_one_and_draw_one(g: &mut dyn cantrip_api::Game, asker: &Asker, parts: &[Replaced]) -> Vec<Together> {
        assert!(matches!(parts, [Replaced { before: Proposal::DrawInstruction(b), .. }] if b.player == asker.controller && b.count >= 2));
        g.gain_life(asker.controller, 1);
        g.draw(asker.controller, 1);
        Vec::new()
    }
    /// "If you would draw two or more cards, instead you gain 1 life and draw a card."
    static COUNT_COLLECTOR: CardDef = CardDef {
        name: "Draw instruction collector",
        replacements: &[replacement(ReplacementKind::DrawInstruction, you_would_draw_two_or_more, none_of_them, "gain 1 life and draw a card instead").then(gain_one_and_draw_one)],
        ..DOUBLER
    };
    static FIRST_DOUBLER: CardDef = CardDef {
        name: "Draw receipt first draw doubler",
        replacements: &[replacement(ReplacementKind::Draw, first_draw, instead, "draws two the first time").then(draw_two)],
        ..DOUBLER
    };

    /// A game whose first player has each of `cards` in the zone beside it, a hand of seven Fillers and ten more in the
    /// library, and a frame whose run is given `answers`.
    fn game(cards: &[(&'static CardDef, Zone)], answers: Vec<Answer>) -> Game {
        let table: &'static CardTable =
            Box::leak(Box::new(CardTable::new([&FILLER, &DOUBLER, &GAINER, &GRAVE_GAINER, &LIMITER, &DENIER, &PEACE, &LASTING_DENIER, &LASTING_ONCE, &LASTING_MANA, &PRINTED_DAMAGE, &LASTING_DAMAGE, &ONCE_DAMAGE, &LASTING_TOKENS,
                &COUNT_BOOSTER, &COUNT_SAME, &COUNT_OPTIONAL, &COUNT_COLLECTOR, &FIRST_DOUBLER, &GAINER_EMBLEM,
                &CAPTURE, &PRIVATE, &CAPTURE_NESTED, &CAPTURE_MANA, &CAPTURE_DAMAGE, &NAMED_PLAYER, &NAMED_THEN, &CAPTURE_CHOICE])));
        let deck: Vec<CardId> = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
        let mut game = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new()], ..Default::default() });
        for &(def, to) in cards {
            let id = game.state.push_obj(Obj::new(table.id_of(def), ME, to));
            game.state.zone_push(to, id);
        }
        game.state.frame_push(Frame::new(FrameKind::Settle));
        let at = game.state.agenda.len() - 1;
        game.state.update_frame(at, |f| f.answers = answers.into_iter().map(|a| (None, a)).collect());
        game
    }

    /// Has the first player draw `count` cards: their hand, library and life afterwards.
    fn draw(game: &mut Game, count: u32) -> (usize, usize, i32) {
        let frame = game.state.agenda.len() - 1;
        let mut cx = Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::ops::draw_cards(&mut cx, ME, count);
        assert!(cx.s().agenda[frame].pending.is_none(), "every question was answered");
        let s = cx.s();
        (s.zone(Zone::hand(ME)).len(), s.zone(Zone::library(ME)).len(), s.player(ME).life)
    }

    fn draw_receipt(game: &mut Game, count: u32) -> Vec<ObjectId> {
        let frame = game.state.agenda.len() - 1;
        let mut cx = Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let cards = cantrip_api::Game::draw_with_receipt(&mut cx, ME, count);
        assert!(cx.s().agenda[frame].pending.is_none(), "every question was answered");
        cards
    }

    /// An emblem's replacement effect functions in the command zone (CR 114.4); a card's there, a commander's, does not (CR 113.6).
    #[test]
    fn an_emblem_replaces_from_the_command_zone_and_a_card_there_does_not() {
        let before = draw(&mut game(&[], vec![]), 0);
        assert_eq!(draw(&mut game(&[(&GAINER_EMBLEM, Zone::COMMAND)], vec![]), 1), (before.0, before.1, before.2 + 1));
        assert_eq!(draw(&mut game(&[(&GAINER, Zone::COMMAND)], vec![]), 1), (before.0 + 1, before.1 - 1, before.2));
    }

    #[test]
    fn draw_receipt_returns_the_drawn_incarnations_in_draw_order() {
        let mut game = game(&[], vec![]);
        let before = game.state.zone(Zone::library(ME)).to_vec();
        let cards = draw_receipt(&mut game, 2);
        let recorded: Vec<_> = game.history().this_turn().iter().filter_map(|r| match r.event {
            Event::Drew { player: ME, card } => Some(card), _ => None,
        }).collect();
        assert_eq!(cards.len(), 2);
        assert_eq!(cards, recorded);
        assert!(cards.iter().all(|id| game.state.zone(Zone::hand(ME)).contains(id) && !before.contains(id)));
    }

    #[test]
    fn draw_receipt_excludes_replacement_draws_without_suppressing_them() {
        let mut game = game(&[(&DOUBLER, Zone::BATTLEFIELD)], vec![]);
        assert!(draw_receipt(&mut game, 1).is_empty());
        assert_eq!(game.history().drawn(ME), 2);
        assert_eq!(game.state.zone(Zone::hand(ME)).len(), 9);
    }

    #[test]
    fn draw_receipt_retains_a_later_unreplaced_draw_of_the_same_instruction() {
        let mut game = game(&[(&FIRST_DOUBLER, Zone::BATTLEFIELD)], vec![]);
        let cards = draw_receipt(&mut game, 2);
        assert_eq!(game.history().drawn(ME), 3);
        assert_eq!(cards.len(), 1);
        assert!(matches!(game.history().this_turn().last().unwrap().event, Event::Drew { card, .. } if cards == [card]));
    }

    #[test]
    fn draw_receipt_excludes_a_nondraw_replacement() {
        let mut game = game(&[(&GAINER, Zone::BATTLEFIELD)], vec![]);
        assert!(draw_receipt(&mut game, 1).is_empty());
        assert_eq!(game.history().drawn(ME), 0);
        assert_eq!(game.state.player(ME).life, 21);
    }

    #[test]
    fn draw_receipt_records_instruction_replacement_even_when_its_count_is_unchanged() {
        for (definition, actual) in [(&COUNT_BOOSTER, 2), (&COUNT_SAME, 1)] {
            let mut game = game(&[(definition, Zone::BATTLEFIELD)], vec![]);
            assert!(draw_receipt(&mut game, 1).is_empty());
            assert_eq!(game.history().drawn(ME), actual);
        }
    }

    /// CR 121.2a, 614.11: what an effect does instead of an instruction to draw several cards is done once, before any draw left.
    #[test]
    fn what_replaces_a_draw_instruction_is_done_once_and_not_for_one_card() {
        let cards = [(&COUNT_COLLECTOR, Zone::BATTLEFIELD)];
        assert_eq!(draw(&mut game(&cards, vec![]), 3), (8, 9, 21));
        assert_eq!(draw(&mut game(&cards, vec![]), 1), (8, 9, 20));
        assert_eq!(draw(&mut game(&cards, vec![]), 0), (7, 10, 20));
        assert!(draw_receipt(&mut game(&cards, vec![]), 3).is_empty());
    }

    /// CR 614.5: the draw made instead can be doubled, and those two are not replaced by the same effect again.
    #[test]
    fn what_replaces_a_draw_instruction_is_open_to_other_replacements_but_not_itself() {
        let cards = [(&COUNT_COLLECTOR, Zone::BATTLEFIELD), (&DOUBLER, Zone::BATTLEFIELD)];
        assert_eq!(draw(&mut game(&cards, vec![]), 3), (9, 8, 21));
    }

    #[test]
    fn draw_receipt_distinguishes_a_declined_instruction_replacement() {
        for (answer, receipts, actual) in [(Answer::No, 1, 1), (Answer::Yes, 0, 2)] {
            let mut game = game(&[(&COUNT_OPTIONAL, Zone::BATTLEFIELD)], vec![answer]);
            assert_eq!(draw_receipt(&mut game, 1).len(), receipts);
            assert_eq!(game.history().drawn(ME), actual);
        }
    }

    #[test]
    fn draw_receipt_is_not_erased_by_an_unrelated_replacement() {
        let mut game = game(&[(&PEACE, Zone::BATTLEFIELD)], vec![]);
        assert_eq!(draw_receipt(&mut game, 1).len(), 1);
    }

    #[test]
    fn draw_receipt_handles_draw_limits_and_empty_libraries() {
        let mut limited = game(&[(&LIMITER, Zone::BATTLEFIELD)], vec![]);
        assert_eq!(draw_receipt(&mut limited, 2).len(), 1);
        assert_eq!(limited.history().drawn(ME), 1);
        assert!(draw_receipt(&mut limited, 1).is_empty());
        let mut empty = game(&[], vec![]);
        assert_eq!(draw_receipt(&mut empty, 10).len(), 10);
        assert!(draw_receipt(&mut empty, 0).is_empty());
        assert!(!empty.state.player(ME).drew_from_empty);
        assert!(draw_receipt(&mut empty, 1).is_empty());
        assert!(empty.state.player(ME).drew_from_empty);
    }

    /// A copy of a merged permanent carries exception texts on both its topmost and lower components. Replacement
    /// and prevention lookup must use the same component of origin as the static-ability walk, not the text's index.
    #[test]
    fn replacement_texts_keep_the_copy_exceptions_component_of_origin() {
        let mut g = game(&[(&FILLER, Zone::BATTLEFIELD)], Vec::new());
        let id = g.state.battlefield()[0];
        let (top, lower, below, own) = (g.cards.id_of(&FILLER), g.cards.id_of(&DOUBLER), g.cards.id_of(&GAINER), g.cards.id_of(&PEACE));
        let merged = g.state.merged_sources_push(&[Copiable::of(lower).with_text(below)]);
        let values = Copiable { merged, ..Copiable::of(top).with_text(own) };
        g.state.update_obj(id, |o| o.copy = Some(values));
        let link = Some(g.cards.component_link(&g.state, id, lower));
        let frame = g.state.agenda.len() - 1;
        let cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let texts: Vec<_> = source_texts_linked(&cx, id).map(|(c, l)| (cx.cards().get(c).name, l)).collect();
        assert_eq!(texts, [(FILLER.name, None), (DOUBLER.name, link), (GAINER.name, link), (PEACE.name, None)]);
    }

    /// CR 614.5: each of two "draw two cards instead" effects has one opportunity at a draw and at the draws it is replaced
    /// by. The first replaces the draw with two; the second replaces each of those with two more, and neither applies again,
    /// so one draw is four cards (Thought Reflection's ruling). The player is asked once, at the first draw.
    #[test]
    fn two_effects_that_draw_two_instead_make_one_draw_four_cards() {
        let mut game = game(&[(&DOUBLER, Zone::BATTLEFIELD), (&DOUBLER, Zone::BATTLEFIELD)], vec![Answer::Index(0)]);
        assert_eq!(draw(&mut game, 1), (7 + 4, 10 - 4, 20));
    }

    /// CR 614.6: a replaced draw never happens, so no other effect replaces it as well: of two "gain 1 life instead"
    /// effects only the one chosen applies.
    #[test]
    fn a_draw_replaced_is_not_replaced_again() {
        let mut game = game(&[(&GAINER, Zone::BATTLEFIELD), (&GAINER, Zone::BATTLEFIELD)], vec![Answer::Index(1)]);
        assert_eq!(draw(&mut game, 1), (7, 10, 21));
    }

    /// CR 121.2b, 614.17c: a card the player can't draw is not drawn and its draw is not replaced. The first draw of the
    /// turn is replaced by two, of which only the first is drawn; with the life gain instead, the first draw is replaced
    /// and so not drawn (CR 614.6), the next is too, and once a card has been drawn the draw after it can't happen, so
    /// nothing replaces it.
    #[test]
    fn a_draw_that_cant_happen_is_not_replaced() {
        let mut game = game(&[(&LIMITER, Zone::BATTLEFIELD), (&DOUBLER, Zone::BATTLEFIELD)], Vec::new());
        assert_eq!(draw(&mut game, 1), (8, 9, 20));
        assert_eq!(draw(&mut game, 1), (8, 9, 20));
        let mut game = game_with(&[(&LIMITER, Zone::BATTLEFIELD), (&GAINER, Zone::BATTLEFIELD)]);
        assert_eq!(draw(&mut game, 2), (7, 10, 22));
    }

    /// CR 121.4, 121.6: "draw 2^32 or more cards" (Mathemagics) against an empty library returns at once with a replacement
    /// effect of another event (Rest in Peace) in play; only an effect that would replace this player's draw keeps it going.
    #[test]
    fn an_unrelated_replacement_effect_does_not_keep_an_empty_library_drawing() {
        let mut game = game_with(&[(&PEACE, Zone::BATTLEFIELD)]);
        assert_eq!(draw(&mut game, 10), (17, 0, 20));
        assert_eq!(draw(&mut game, u32::MAX), (17, 0, 20));
        assert!(game.state.player(ME).drew_from_empty);
    }

    fn game_with(cards: &[(&'static CardDef, Zone)]) -> Game {
        game(cards, Vec::new())
    }

    /// CR 702.52a, 614.1a: an ability that functions in its card's graveyard replaces its owner's draws from there, and only
    /// from there; "you may" asks, and declined, the draw goes on as it was (CR 616.1).
    #[test]
    fn a_graveyard_replacement_functions_only_in_the_graveyard_and_may_be_declined() {
        let mut game = game(&[(&GRAVE_GAINER, Zone::graveyard(ME))], vec![Answer::Yes]);
        assert_eq!(draw(&mut game, 1), (7, 10, 21));
        let mut game = game_with(&[(&GRAVE_GAINER, Zone::BATTLEFIELD)]);
        assert_eq!(draw(&mut game, 1), (8, 9, 20));
        let mut game = self::game(&[(&GRAVE_GAINER, Zone::graveyard(ME))], vec![Answer::No]);
        assert_eq!(draw(&mut game, 1), (8, 9, 20));
    }

    #[test]
    fn a_concession_before_an_optional_replacement_removes_its_source() {
        static FAMILIAR: CardDef = CardDef {
            name: "Obstinate Familiar probe",
            types: TypeSet::of(&[CardType::Creature]),
            replacements: &[replacement(ReplacementKind::Draw, you_would_draw, instead, "skip that draw instead").optional(&SKIP)],
            ..CardDef::BLANK
        };
        let owner = PlayerId(2);
        let table = Box::leak(Box::new(CardTable::new([&FILLER, &FAMILIAR])));
        let deck = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
        let mut game = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new(), Vec::new(), Vec::new()], ..Default::default() });
        let source = game.state.push_obj(Obj::new(table.id_of(&FAMILIAR), owner, Zone::BATTLEFIELD));
        game.state.update_obj(source, |o| o.controller = ME);
        game.state.zone_push(Zone::BATTLEFIELD, source);
        game.state.frame_push(Frame::new(FrameKind::Settle));
        let frame = game.state.agenda.len() - 1;
        game.state.update_frame(frame, |f| f.conceded.push((0, 0, owner)));
        assert_eq!(draw(&mut game, 1), (8, 9, 20));
        assert!(game.state.player(owner).lost);
    }

    /// CR 109.5: "you may ... instead" is the choice of the effect's controller, not of the affected player (CR 616.1 gives
    /// that one only the order). Your effect on an opponent's draw asks you, and taken, they draw nothing.
    #[test]
    fn an_optional_replacement_is_chosen_by_its_controller_not_the_affected_player() {
        let mut game = game(&[(&DENIER, Zone::BATTLEFIELD)], Vec::new());
        let them = PlayerId(1);
        let frame = game.state.agenda.len() - 1;
        game.state.update_frame(frame, |f| f.answers = vec![(Some(ME), Answer::Yes)]);
        let mut cx = Cx { g: &mut game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::ops::draw_cards(&mut cx, them, 1);
        assert!(cx.s().agenda[frame].pending.is_none(), "the controller's answer was the one asked for");
        assert!(cx.s().zone(Zone::hand(them)).is_empty(), "the draw was replaced");
    }

    /// A lasting optional replacement asks its effect controller, even when another player is affected; declining
    /// leaves the original draw intact (CR 614.1a, 616.1).
    #[test]
    fn a_lasting_optional_replacement_asks_its_controller_and_can_be_declined() {
        for (answer, hand, library) in [(Answer::Yes, 7, 10), (Answer::No, 8, 9)] {
            let mut g = game(&[(&LASTING_DENIER, Zone::BATTLEFIELD)], vec![]);
            let source = g.state.battlefield()[0];
            let card = g.cards.id_of(&LASTING_DENIER);
            let controller = PlayerId(1);
            let frame = g.state.agenda.len() - 1;
            g.state.update_frame(frame, |f| f.answers = vec![(Some(controller), answer)]);
            let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            cantrip_api::Game::add_player_effect(&mut cx, controller, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
            assert_eq!(draw(&mut g, 1), (hand, library, 20));
        }
    }

    #[test]
    fn competing_lasting_optional_is_ordered_by_affected_player_then_asked_of_controller() {
        for (choice, expected) in [(Answer::Yes, (7, 10, 20)), (Answer::No, (7, 10, 21))] {
            let mut g = game(&[(&GAINER, Zone::BATTLEFIELD), (&LASTING_DENIER, Zone::BATTLEFIELD)], vec![]);
            let source = g.state.battlefield()[1];
            let card = g.cards.id_of(&LASTING_DENIER);
            let them = PlayerId(1);
            let frame = g.state.agenda.len() - 1;
            g.state.update_frame(frame, |f| f.answers = vec![(Some(ME), Answer::Index(1)), (Some(them), choice)]);
            let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            cantrip_api::Game::add_player_effect(&mut cx, them, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
            assert_eq!(draw(&mut g, 1), expected);
        }
    }

    #[test]
    fn declined_lasting_once_remains_for_the_next_event_then_is_consumed() {
        let mut g = game(&[(&LASTING_ONCE, Zone::BATTLEFIELD)], vec![Answer::No, Answer::Yes]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&LASTING_ONCE);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
        assert_eq!(draw(&mut g, 2), (8, 9, 20));
        assert!(!g.state.effects.iter().any(|e| matches!(e.kind, EffectKind::ReplacementRule { card: c, .. } if c == card)));
    }

    #[test]
    fn competing_lasting_damage_is_ordered_by_recipient_and_offered_to_effect_controller() {
        for choice in [Answer::Yes, Answer::No] {
            let mut g = game(&[(&PRINTED_DAMAGE, Zone::BATTLEFIELD), (&LASTING_DAMAGE, Zone::BATTLEFIELD)], vec![]);
            let source = g.state.battlefield()[1];
            let card = g.cards.id_of(&LASTING_DAMAGE);
            let them = PlayerId(1);
            let frame = g.state.agenda.len() - 1;
            g.state.update_frame(frame, |f| f.answers = vec![(Some(ME), Answer::Index(1)), (Some(them), choice.clone())]);
            let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            cantrip_api::Game::add_player_effect(&mut cx, them, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
            let event = DamageEvent { source, target: Target::Player(ME), amount: 2, combat: false, heal_marked: false, shielded: None };
            let parts = damage_event(&mut cx, &[event], &mut Vec::new());
            assert!(cx.s().agenda[frame].pending.is_none());
            assert_eq!(parts[0].event.target, if choice == Answer::Yes { Target::Player(them) } else { Target::Player(ME) });
            assert_eq!(parts[0].event.amount, if choice == Answer::Yes { 2 } else { 0 });
        }
    }

    #[test]
    fn lasting_once_damage_replacement_waits_after_decline() {
        let mut g = game(&[(&ONCE_DAMAGE, Zone::BATTLEFIELD)], vec![]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&ONCE_DAMAGE);
        let them = PlayerId(1);
        let frame = g.state.agenda.len() - 1;
        g.state.update_frame(frame, |f| f.answers = vec![(Some(them), Answer::No), (Some(them), Answer::Yes)]);
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, them, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
        let event = DamageEvent { source, target: Target::Player(ME), amount: 2, combat: false, heal_marked: false, shielded: None };
        let first = damage_event(&mut cx, &[event], &mut Vec::new());
        let second = damage_event(&mut cx, &[event], &mut Vec::new());
        let third = damage_event(&mut cx, &[event], &mut Vec::new());
        assert_eq!([first[0].event.target, second[0].event.target, third[0].event.target], [Target::Player(ME), Target::Player(them), Target::Player(ME)]);
        assert!(cx.s().agenda[frame].pending.is_none());
    }

    #[test]
    fn lasting_optional_draw_uses_stand_in_after_its_controller_leaves() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &LASTING_DENIER])));
        let deck = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
        let mut g = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new(), Vec::new()], ..Default::default() });
        let source = g.state.push_obj(Obj::new(table.id_of(&LASTING_DENIER), ME, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, source);
        g.state.frame_push(Frame::new(FrameKind::Settle));
        let card = g.cards.id_of(&LASTING_DENIER);
        let them = PlayerId(1);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, them, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
        cx.g.state.update_frame(frame, |f| { f.conceded.push((0, 0, them)); f.answers = vec![(Some(PlayerId(2)), Answer::Yes)]; });
        assert_eq!(draw(&mut g, 1), (7, 10, 20));
        assert!(g.state.player(them).lost);
    }

    #[test]
    fn optional_partial_redirection_to_live_player_is_offered_and_applies() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &PARTIAL_OPTIONAL])));
        let deck = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
        let mut g = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new(), Vec::new()], ..Default::default() });
        let source = g.state.push_obj(Obj::new(table.id_of(&PARTIAL_OPTIONAL), ME, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, source);
        g.state.frame_push(Frame::new(FrameKind::Settle));
        let card = g.cards.id_of(&PARTIAL_OPTIONAL);
        let frame = g.state.agenda.len() - 1;
        g.state.update_frame(frame, |f| f.answers = vec![(Some(ME), Answer::Yes)]);
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
        let event = DamageEvent { source, target: Target::Player(ME), amount: 2, combat: false, heal_marked: false, shielded: None };
        let parts = damage_event(&mut cx, &[event], &mut Vec::new());
        assert!(cx.s().agenda[frame].pending.is_none());
        assert!(parts.iter().any(|p| p.event.target == Target::Player(ME) && p.event.amount == 1));
        assert!(parts.iter().any(|p| p.event.target == Target::Player(PlayerId(1)) && p.event.amount == 1));
    }

    #[test]
    fn optional_partial_redirection_to_departed_player_is_not_offered() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &PARTIAL_OPTIONAL])));
        let deck = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
        let mut g = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new(), Vec::new()], ..Default::default() });
        let source = g.state.push_obj(Obj::new(table.id_of(&PARTIAL_OPTIONAL), ME, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, source);
        g.state.frame_push(Frame::new(FrameKind::Settle));
        let card = g.cards.id_of(&PARTIAL_OPTIONAL);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
        crate::ops::concede(&mut cx, PlayerId(1));
        let event = DamageEvent { source, target: Target::Player(ME), amount: 2, combat: false, heal_marked: false, shielded: None };
        let parts = damage_event(&mut cx, &[event], &mut Vec::new());
        assert!(cx.s().agenda[frame].pending.is_none(), "an impossible partial redirect is not a choice");
        assert_eq!((parts[0].event.target, parts[0].event.amount), (Target::Player(ME), 2));
    }

    #[test]
    fn concession_makes_lasting_redirection_to_the_departed_player_inapplicable() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &LASTING_DAMAGE])));
        let deck = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
        let mut g = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new(), Vec::new()], ..Default::default() });
        let source = g.state.push_obj(Obj::new(table.id_of(&LASTING_DAMAGE), ME, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, source);
        g.state.frame_push(Frame::new(FrameKind::Settle));
        let card = g.cards.id_of(&LASTING_DAMAGE);
        let them = PlayerId(1);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, them, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
        cx.g.state.update_frame(frame, |f| f.conceded.push((0, 0, them)));
        let event = DamageEvent { source, target: Target::Player(ME), amount: 2, combat: false, heal_marked: false, shielded: None };
        let parts = damage_event(&mut cx, &[event], &mut Vec::new());
        assert!(cx.s().player(them).lost);
        assert!(cx.s().agenda[frame].pending.is_none(), "no choice is offered for impossible redirection");
        assert_eq!((parts[0].event.target, parts[0].event.amount), (Target::Player(ME), 2));
    }

    /// A lasting optional replacement of a token creation is its controller's to take, once for the event: declined,
    /// the tokens are created as they would be (CR 614.1a, 616.1).
    #[test]
    fn a_lasting_optional_token_replacement_can_be_declined() {
        for (answer, made) in [(Answer::Yes, 2), (Answer::No, 1)] {
            let mut g = game(&[(&LASTING_TOKENS, Zone::BATTLEFIELD)], vec![answer]);
            let source = g.state.battlefield()[0];
            let card = g.cards.id_of(&LASTING_TOKENS);
            let token = g.cards.id_of(&FILLER);
            let frame = g.state.agenda.len() - 1;
            let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
            let out = token_batch(&mut cx, &[(token, None, ME)]);
            assert_eq!(out.map_or(1, |(tokens, _)| tokens.len()), made);
        }
    }

    fn draw_while_on_battlefield(q: &dyn Query, _: &Asker, affected: ObjectId, p: &Proposal) -> bool {
        matches!(p, Proposal::Draw(_)) && q.is_on_battlefield(affected)
    }
    fn tokens_while_on_battlefield(q: &dyn Query, _: &Asker, affected: ObjectId, p: &Proposal) -> bool {
        matches!(p, Proposal::TokenCreation(_)) && q.is_on_battlefield(affected)
    }
    /// A lasting optional draw replacement and token replacement that apply only while their source is on the battlefield.
    static FIELD_DENIER: CardDef = CardDef {
        name: "Lasting optional replacement while on the battlefield probe",
        types: TypeSet::of(&[CardType::Enchantment]),
        granted_replacements: &[
            granted_replacement(ReplacementKind::Draw, draw_while_on_battlefield, skip_draw, "skip the draw").optional(&SKIP),
            granted_replacement(ReplacementKind::TokenCreation, tokens_while_on_battlefield, twice_as_many, "twice that many").optional(&SKIP),
        ],
        ..CardDef::BLANK
    };

    /// A game of four, with `FIELD_DENIER` on the battlefield owned by the third player and its lasting effect `index`
    /// controlled by the first, and the third conceding at the run's first question.
    fn field_denier_with_its_owner_conceding(index: u8) -> (Game, PlayerId) {
        let owner = PlayerId(2);
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &FIELD_DENIER])));
        let deck = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
        let mut g = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new(), Vec::new(), Vec::new()], ..Default::default() });
        let source = g.state.push_obj(Obj::new(table.id_of(&FIELD_DENIER), owner, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, source);
        g.state.frame_push(Frame::new(FrameKind::Settle));
        let card = g.cards.id_of(&FIELD_DENIER);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index, value: 0, player: None }, Duration::EndOfTurn);
        g.state.update_frame(frame, |f| f.conceded.push((0, 0, owner)));
        (g, owner)
    }

    /// A concession at a lasting optional replacement's question that ends its applying (its source leaves the game with its
    /// owner, CR 800.4a) rebuilds the candidates before anyone is asked: the draw goes on as it was (CR 614.1a).
    #[test]
    fn a_concession_before_a_lasting_optional_replacement_refreshes_its_candidates() {
        let (mut g, owner) = field_denier_with_its_owner_conceding(0);
        assert_eq!(draw(&mut g, 1), (8, 9, 20));
        assert!(g.state.player(owner).lost);
    }

    /// The same for a token creation, which meets its replacements part by part (`apply_to_each_part`).
    #[test]
    fn a_concession_before_a_lasting_optional_token_replacement_refreshes_its_candidates() {
        let (mut g, owner) = field_denier_with_its_owner_conceding(1);
        let token = g.cards.id_of(&FILLER);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let out = token_batch(&mut cx, &[(token, None, ME)]);
        assert!(cx.s().agenda[frame].pending.is_none(), "no one is asked about an effect that no longer applies");
        assert_eq!(out.map_or(1, |(tokens, _)| tokens.len()), 1);
        assert!(g.state.player(owner).lost);
    }

    /// A concession at a once-only lasting optional damage replacement's question that makes its redirection impossible (to
    /// the player who leaves, CR 614.9, 800.4a) rebuilds the event's plan before anyone is asked: the damage is dealt as it
    /// would be, and the effect is still waiting.
    #[test]
    fn a_concession_before_a_once_optional_damage_replacement_rebuilds_the_plan() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &PRINTED_DAMAGE, &ONCE_DAMAGE])));
        let deck = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
        let mut g = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new(), Vec::new()], ..Default::default() });
        let printed = g.state.push_obj(Obj::new(table.id_of(&PRINTED_DAMAGE), ME, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, printed);
        let source = g.state.push_obj(Obj::new(table.id_of(&ONCE_DAMAGE), ME, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, source);
        g.state.frame_push(Frame::new(FrameKind::Settle));
        let card = g.cards.id_of(&ONCE_DAMAGE);
        let them = PlayerId(1);
        let frame = g.state.agenda.len() - 1;
        // The damaged player puts the once-only redirection first; its controller concedes as they would be asked about it.
        g.state.update_frame(frame, |f| { f.answers = vec![(Some(ME), Answer::Index(1))]; f.conceded.push((1, 0, them)); });
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, them, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
        let event = DamageEvent { source, target: Target::Player(ME), amount: 2, combat: false, heal_marked: false, shielded: None };
        let parts = damage_event(&mut cx, &[event], &mut Vec::new());
        assert!(cx.s().player(them).lost);
        assert!(cx.s().agenda[frame].pending.is_none(), "no one is asked about an impossible redirection");
        assert_eq!((parts[0].event.target, parts[0].event.amount), (Target::Player(ME), 0), "the printed effect applies");
    }

    /// An optional damage replacement's question names the damage it is about, as the effects so far have left it
    /// (`Purpose::AskDamage`): Blood of the Martyr asked for each creature Pyroclasm would damage says which one.
    #[test]
    fn an_optional_damage_replacement_asks_about_its_damage() {
        static PRINTED_OPTIONAL: CardDef = CardDef {
            name: "Printed optional damage probe",
            replacements: &[replacement(ReplacementKind::Damage, damage_to_me, no_damage, "deal no damage").optional(&SKIP)],
            ..CardDef::BLANK
        };
        for def in [&LASTING_DAMAGE, &ONCE_DAMAGE, &PRINTED_OPTIONAL] {
            let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, def])));
            let deck = std::iter::repeat_n(table.id_of(&FILLER), 17).collect();
            let mut g = Game::new(table, &crate::Setup { decks: vec![deck, Vec::new()], ..Default::default() });
            let them = PlayerId(1);
            let source = g.state.push_obj(Obj::new(table.id_of(def), them, Zone::BATTLEFIELD));
            g.state.zone_push(Zone::BATTLEFIELD, source);
            g.state.frame_push(Frame::new(FrameKind::Settle));
            let card = g.cards.id_of(def);
            let frame = g.state.agenda.len() - 1;
            let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            if def.replacements.is_empty() {
                cantrip_api::Game::add_player_effect(&mut cx, them, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
            }
            let event = DamageEvent { source, target: Target::Player(ME), amount: 2, combat: false, heal_marked: false, shielded: None };
            damage_event(&mut cx, &[event], &mut Vec::new());
            let asked = cx.s().agenda[frame].pending.clone().expect("the effect's controller is asked");
            assert_eq!(asked.player, them);
            let RequestKind::May { purpose: Purpose::AskDamage(question, about), .. } = asked.kind else { panic!("{:?}", asked.kind) };
            assert_eq!((question.verb, about), ("Skip", DamageAbout { source, to: Target::Player(ME), amount: 2 }), "{}", def.name);
        }
    }

    #[test]
    fn optional_lasting_mana_outcomes_include_decline_and_accept() {
        let mut g = game(&[(&LASTING_MANA, Zone::BATTLEFIELD)], vec![]);
        let source = g.state.battlefield()[0];
        let card = g.cards.id_of(&LASTING_MANA);
        let frame = g.state.agenda.len() - 1;
        let mut cx = Cx { g: &mut g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_player_effect(&mut cx, ME, source, EffectKind::ReplacementRule { card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
        let mut mana = ManaPool::default();
        mana.0[Mana::G as usize] = 1;
        let outcomes = mana_outcomes(&cx, ManaProduction { permanent: source, player: ME, to: ME, mana, restriction: None, lasts: ManaLasts::Step, tapped: true });
        assert_eq!(outcomes.len(), 2);
        assert!(outcomes.iter().any(|m| m.mana.get(Mana::G) == 1));
        assert!(outcomes.iter().any(|m| m.mana.get(Mana::R) == 1));
    }

    /// What the effects before it made of an arrival goes with it where an effect sends the card elsewhere (CR 614.6): the source
    /// it would have been exiled with (CR 607.2b) and the counters it would have arrived with. An effect that changes something
    /// else keeps them, and what the one sending it gives it stays, be it a counter of the same kind.
    #[test]
    fn a_later_effect_that_sends_the_card_elsewhere_replaces_its_arrival() {
        let with = |n: i32, void: i32| {
            let mut counters = [0; CounterKind::COUNT];
            counters[CounterKind::PlusOne as usize] = n;
            counters[CounterKind::Void as usize] = void;
            counters
        };
        let linked = Linked { object: ObjectId(5), text: CardId(3), acquired: Acquired::OWN };
        let exiling = ZoneChange {
            put_by: None,
            object: ObjectId(1),
            from: Zone::hand(ME),
            to: Zone::exile(ME),
            reason: ZoneReason::Other,
            controller: ME,
            tapped: false,
            attacking: false,
            counters: with(2, 0),
            counters_by: ME,
            subtypes: SubtypeSet::NONE,
            becomes: AlsoBecomes::NONE,
            reveal: false,
            shuffle: false,
            is_card: true,
            madness: None,
            pays_characteristic: false,
            cycled: false,
            exiled_with: Some(linked),
            sent_by: ObjectId::NONE,
            flashback: false,
            exile_instead: ExileInsteads::NONE,
            bottom: false,
            countered_to: None,
            adventure: false,
            commander_components: [ObjectId::NONE; 8],
            omen: false,
            rebound: false,
            on_adventure: false,
            rebounding: false,
            plotted: false,
            destroy: false,
            regenerated: false,
            regeneration_shield: false,
            shielded: false,
            replaced: false,
        };
        let z = |p: Proposal| match p {
            Proposal::ZoneChange(z) => z,
            _ => unreachable!(),
        };
        let link = |p: Proposal| z(p).exiled_with;
        let before = Proposal::ZoneChange(exiling);
        let mut elsewhere = Proposal::ZoneChange(ZoneChange { to: Zone::library(ME), ..exiling });
        drop_replaced_arrival(&before, &mut elsewhere);
        assert_eq!(link(elsewhere), None, "sent on to a library, it is exiled with nothing");
        assert_eq!(z(elsewhere).counters, with(0, 0), "nor does it have the counters");
        let mut given = Proposal::ZoneChange(ZoneChange { to: Zone::library(ME), counters: with(3, 1), ..exiling });
        drop_replaced_arrival(&before, &mut given);
        assert_eq!(z(given).counters, with(1, 1), "only those the effect sending it there gives it");
        let mut revealed = Proposal::ZoneChange(ZoneChange { reveal: true, ..exiling });
        drop_replaced_arrival(&before, &mut revealed);
        assert_eq!(link(revealed), Some(linked), "still exiled, it stays linked");
        assert_eq!(z(revealed).counters, with(2, 0), "and has its counters");
        let to_graveyard = Proposal::ZoneChange(ZoneChange { to: Zone::graveyard(ME), exiled_with: None, ..exiling });
        let mut exiled = before;
        drop_replaced_arrival(&to_graveyard, &mut exiled);
        assert_eq!(link(exiled), Some(linked), "the effect exiling it links it");
    }
}

#[cfg(test)]
#[path = "counted_redirect_tests.rs"]
mod counted_redirect_tests;
#[cfg(test)]
#[path = "divided_shield_tests.rs"]
mod divided_shield_tests;
#[cfg(test)]
#[path = "prevention_then_tests.rs"]
mod prevention_then_tests;
