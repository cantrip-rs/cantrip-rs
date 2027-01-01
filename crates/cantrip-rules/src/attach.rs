//! Attachment (CR 301.5 Equipment, 301.6 Fortifications, 303.4 Auras, 701.3): what a legal host is, shared by the effect that attaches
//! (CR 701.3b: an illegal attachment does not move), the state-based actions that shake an attachment off
//! (CR 704.5m-n) and an Aura choosing its host as it enters (CR 303.4f), so they can never disagree.

use cantrip_api::*;

use crate::cast::as_cast::WithWords;
use crate::layers::{cast_this_turn_barred, live};
use crate::{Cx, R, ops};

/// Whether `attachment` could be attached to `host` right now (CR 701.3a-b): the host is still the object it was,
/// is not the attachment itself and does not have protection from it (CR 702.16c-d), and is one the attachment's
/// enchant abilities, Equipment's creature, or Fortification's land on the battlefield (CR 301.5c, 301.6), allow.
/// Every restriction applies when it has several attachment subtypes. An Aura that is also a creature can
/// enchant nothing (CR 303.4d). Judged without targeting, so hexproof does not matter. Not `attaching` - an attachment the
/// state-based actions judge where it is (CR 704.5m-n) - it is judged only against the protection that doesn't spare
/// it (CR 702.16n-p, `Chars::protection_removes`). An Aura is judged against what says the host can't be enchanted by it
/// (CR 303.4, `layers::enchanting_forbidden`): "can't be enchanted by other Auras" attaching or attached alike, "can't be
/// enchanted" that "doesn't remove Auras already attached" only attaching.
pub fn host_allows(q: &dyn Query, attachment: ObjectId, host: ObjectId, attaching: bool) -> bool {
    host_allows_how(q, attachment, host, if attaching { How::Attaching } else { How::Attached })
}

/// `host_allows`, asked as `how`.
pub(crate) fn host_allows_how(q: &dyn Query, attachment: ObjectId, host: ObjectId, how: How) -> bool {
    let ac = q.chars(attachment);
    host_allows_as(q, attachment, (&ac).into(), q.controller(attachment), || q.mana_value(attachment), host, how)
}

/// What a host is judged for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum How {
    /// Keeping what is attached to it, as the state-based actions judge it (CR 704.5m-n).
    Attached,
    /// Having it attached (CR 701.3a-b).
    Attaching,
    /// Having it attached by an effect that does so "as though [the host] were a creature": equip planeswalker (Luxior, Giada's Gift's
    /// ruling). It says so of that one attachment, not of what the Equipment may be attached to, so the state-based actions
    /// judge it as they do any other (`Attached`).
    AttachingAsThoughToACreature,
}

/// What an attachment is judged as: its characteristics, and the words each of its enchant abilities is read in
/// (`layers::enchant_words`) where it is judged as it would exist on the battlefield (CR 614.12, `ops::WouldExist`), which the
/// game as it is can't say. `enchants` is None for one that is where it is judged, whose words are looked up as they are read.
#[derive(Clone, Copy)]
pub(crate) struct Judged<'a> {
    chars: &'a Chars,
    enchants: Option<&'a crate::layers::EnchantWords>,
}

impl<'a> From<&'a Chars> for Judged<'a> {
    fn from(chars: &'a Chars) -> Judged<'a> {
        Judged { chars, enchants: None }
    }
}

impl<'a> From<&'a ops::WouldExist> for Judged<'a> {
    fn from(would: &'a ops::WouldExist) -> Judged<'a> {
        Judged { chars: &would.chars, enchants: would.enchants.as_deref() }
    }
}

/// `host_allows` for `attachment` judged as `it` (and the mana value `mana_value` gives) under `controller`:
/// as it is (`host_allows`), or as it would exist on the battlefield when it is about to enter (CR 614.12,
/// `enters_attachable`).
pub(crate) fn host_allows_as(q: &dyn Query, attachment: ObjectId, it: Judged, controller: PlayerId, mana_value: impl FnOnce() -> u32, host: ObjectId, how: How) -> bool {
    let ac = it.chars;
    if attachment == host || !live(q.state(), host) {
        return false;
    }
    let hc = q.chars(host);
    // One already attached is taken off only by protection that doesn't spare it (CR 702.16n-p); one being attached can't be
    // by any (CR 702.16c: "can't be enchanted"; Spectra Ward's ruling). Protection is a permanent's
    // static ability, functioning only on the battlefield (CR 113.6, 702.16c: "a permanent ... with protection"): a
    // creature card in a graveyard that an Aura enchants (Animate Dead's "enchant creature card in a graveyard") has none.
    let protected = if !q.is_on_battlefield(host) {
        false
    } else if how == How::Attached {
        hc.protection_removes(attachment, ac, mana_value, controller, || q.history().attached_since(attachment, host))
    } else {
        hc.protected_from_by(ac, mana_value, controller)
    };
    if protected || q.is_on_battlefield(host) && cast_this_turn_barred(&hc, q.state(), || q.history(), attachment) {
        return false;
    }
    kinds_allow(q, it, attachment, controller, Target::Object(host), how)
}

/// Each subtype restricts attachment independently; Battles cannot be attached
/// at all (CR 310.10). Used for current and prospective objects and player hosts.
fn kinds_allow(q: &dyn Query, it: Judged, source: ObjectId, controller: PlayerId, host: Target, how: How) -> bool {
    let ac = it.chars;
    let attaching = how != How::Attached;
    if ac.is(CardType::Battle) {
        return false;
    }
    let equipment = ac.has_subtype(Subtype::Equipment);
    let fortification = ac.has_subtype(Subtype::Fortification);
    if equipment {
        // An Equipment that's a creature can't equip unless it has reconfigure (CR 301.5c), and then only as it attaches.
        // The ability is of its text box (CR 612.5), and lost with its others (CR 613.1f).
        let creature_ok = attaching && !ac.lost_all && q.card(ac.text).reconfigure;
        if (ac.is(CardType::Creature) && !creature_ok)
            || !host.object().is_some_and(|id| q.is_on_battlefield(id) && (how == How::AttachingAsThoughToACreature || q.chars(id).is(CardType::Creature))) {
            return false;
        }
    }
    if fortification && (ac.is(CardType::Creature)
        || !host.object().is_some_and(|id| q.is_on_battlefield(id) && q.chars(id).is(CardType::Land))) {
        return false;
    }
    if ac.has_subtype(Subtype::Aura) {
        return !ac.is(CardType::Creature)
            && enchants_allow(q, it, source, controller, host)
            && host.object().is_none_or(|h| !q.enchanting_forbidden(h, source, attaching));
    }
    equipment || fortification
}

/// Whether an object about to enter the battlefield attached to `host` - put there by an effect that names the host, so
/// nothing is chosen (CR 303.4f) - would enter attached to it: judged on it as it would exist there (`it`, CR 614.12) under
/// `controller`, against the game as it is before it moves. An Aura must be able to enchant `host` as `aura_hosts` would offer
/// it (CR 303.4i: otherwise it stays where it is), so not itself nor anything in `entering`, the objects entering with it; an
/// Equipment must be able to equip it (CR 301.5e: otherwise it enters unattached). What the move
/// (`ops::put_all_onto_battlefield_attached`) and the question before it (`ops::could_enter_attached`) both judge by.
pub(crate) fn enters_attachable<'a>(cx: &Cx, id: ObjectId, it: impl Into<Judged<'a>>, controller: PlayerId, mana_value: u32, host: ObjectId, entering: &[ObjectId]) -> bool {
    let it: Judged = it.into();
    if entering.contains(&host) { return false; }
    let kind = if it.chars.has_subtype(Subtype::Aura) {
        // The zones `aura_hosts` looks in.
        matches!(cx.s().obj(host).zone.kind(), ZoneKind::Battlefield | ZoneKind::Graveyard)
    } else {
        it.chars.has_subtype(Subtype::Equipment) || it.chars.has_subtype(Subtype::Fortification)
    };
    kind && host_allows_as(cx, id, it, controller, || mana_value, host, How::Attaching)
}

/// The enchant abilities an Aura has (CR 702.5a): among its abilities as the layers leave them (`AbilityRef::enchant`), its
/// card's printed one and each an effect gave it (`EffectKind::Enchant`: Necromancy, `EntersAs::aura`). A "loses all
/// abilities" takes them as it takes any ability (CR 613.1f).
fn enchants<'a>(q: &'a dyn Query, chars: &'a Chars) -> impl Iterator<Item = (usize, AbilityRef, TargetSpec)> + 'a {
    chars.abilities.iter().enumerate().filter_map(move |(slot, a)| {
        let a = (*a)?;
        match a.index {
            AbilityRef::ENCHANT => q.card(a.card).enchant,
            AbilityRef::ENCHANT_GIVEN => q.card(a.card).becomes_aura_enchant,
            _ => None,
        }.map(|spec| (slot, a, spec))
    })
}

/// Whether an Aura with these characteristics may enchant `what` (CR 303.4a, 303.4c, 704.5m): each of its enchant
/// abilities allows it, as each restricts what it can enchant (CR 702.5c). One that has lost its enchant abilities is
/// restricted by none: what it is attached to is not illegal on that ground. Each is read in the words of its own text (CR
/// 612.1, 612.3, `layers::enchant_words`): one an effect gave the Aura in those of the text that gave it, whatever has changed
/// the Aura's text (Old-Growth Troll returned by an ability whose "Forest" was changed to "Island" enchants an Island).
fn enchants_allow(q: &dyn Query, it: Judged, source: ObjectId, controller: PlayerId, what: Target) -> bool {
    // An enchant ability reads its Aura's own text, not that of another ability of it being read.
    let _others = q.others_text();
    let chars = it.chars;
    let looked_up = if it.enchants.is_none() { crate::layers::enchant_words(q.card_table(), q.state(), q.events(), source, chars) } else { None };
    let words = it.enchants.or(looked_up.as_deref());
    enchants(q, chars).all(|(slot, ability, spec)| {
        // Asked as that enchant ability, `source`'s under `controller` (CR 113.2c).
        let acquisition = crate::layers::instance(q.card_table(), q.state(), q.events(), source, chars, slot);
        let asker = Asker::ability(source, controller, AbilityInstance { ability, acquisition }, None);
        match words {
            None => (spec.filter)(q, &asker, what),
            Some(words) => (spec.filter)(&WithWords { q, source, words: words[slot], into: Target::None, value: 0, player: None }, &asker, what),
        }
    })
}

/// Whether an Aura with "enchant player" can enchant `player` right now (CR 303.4, 704.5m): a player still in the game,
/// without protection from it (CR 702.16c: from what it is, CR 702.16a, from everything, 702.16j, or from its controller,
/// 702.16k), whom its enchant abilities allow. An Aura that is also a creature can enchant no one (CR 303.4d).
pub fn player_allows(cx: &Cx, aura: ObjectId, player: PlayerId) -> bool {
    let q: &dyn Query = cx;
    player_allows_as(cx, aura, (&q.chars(aura)).into(), q.controller(aura), || q.mana_value(aura), player)
}

/// `player_allows` for the Aura `aura` judged as `it` (and the mana value `mana_value` gives) under
/// `controller`: as it is (`player_allows`), or as it would exist on the battlefield when it is about to enter
/// (`enters_attachable_to_player`, `aura_hosts`). Attached or attaching is one question: no Aura gives the player it
/// enchants a protection that spares an Aura (CR 702.16n is about an enchanted creature).
fn player_allows_as(cx: &Cx, aura: ObjectId, it: Judged, controller: PlayerId, mana_value: impl Fn() -> u32, player: PlayerId) -> bool {
    if cx.s().player(player).lost
        || crate::layers::player_protection(cx.cards(), cx.s(), &cx.g.log, player, controller, || (*it.chars, mana_value())).is_some()
    {
        return false;
    }
    kinds_allow(cx, it, aura, controller, Target::Player(player), How::Attached)
}

/// Whether an Aura about to enter the battlefield attached to `player` - an Aura spell resolving, which names the player it
/// targeted (CR 608.3c) - could enchant them: judged on it as it would exist there (`it`, CR 614.12) under `controller`
/// (`player_allows`). Otherwise it doesn't enter (CR 303.4i).
pub(crate) fn enters_attachable_to_player<'a>(cx: &Cx, id: ObjectId, it: impl Into<Judged<'a>>, controller: PlayerId, mana_value: u32, player: PlayerId) -> bool {
    let it: Judged = it.into();
    it.chars.has_subtype(Subtype::Aura) && player_allows_as(cx, id, it, controller, || mana_value, player)
}

/// What an Aura card about to enter would enchant (CR 303.4f: "a legal object or player"): the battlefield, then the
/// graveyards, as the C# engine lists them, leaving out itself and everything entering with it; then the players, in turn
/// order, still in the game and without protection from it (CR 702.16c). Judged on the Aura as it would exist there
/// (`it`, CR 614.12) under `controller`: each of its enchant abilities allows it, and it has no protection from the
/// Aura. An Aura that would be a creature can enchant nothing (CR 303.4d).
pub(crate) fn aura_hosts<'a>(cx: &Cx, aura: ObjectId, it: impl Into<Judged<'a>>, controller: PlayerId, mana_value: u32, entering: &[ObjectId]) -> Vec<Target> {
    let it: Judged = it.into();
    if it.chars.is(CardType::Creature) {
        return Vec::new();
    }
    let state = cx.s();
    let mut zones = vec![Zone::BATTLEFIELD];
    zones.extend(state.seats().map(Zone::graveyard));
    let mut hosts = Vec::new();
    for zone in zones {
        for &id in state.zone(zone) {
            let target = Target::Object(id);
            if entering.contains(&id) || !host_allows_as(cx, aura, it, controller, || mana_value, id, How::Attaching) {
                continue;
            }
            hosts.push(target);
        }
    }
    for p in state.apnap() {
        if player_allows_as(cx, aura, it, controller, || mana_value, p) {
            hosts.push(Target::Player(p));
        }
    }
    hosts
}

/// Whether a card about to enter may do so as an Aura that chooses what it enchants (CR 303.4f): one that prints an enchant
/// ability, or one the effect putting it there makes an Aura (`EntersAs::aura`). Whether it is an Aura as it enters is
/// judged on it as it would exist there (`choose_aura_hosts`, CR 614.12).
fn enters_as_aura(cx: &Cx, m: &ops::Moving) -> bool {
    let Some(e) = m.entering else { return false };
    cx.card(ops::entering_card(cx, &e)).enchant.is_some() || e.becomes.is_some_and(|b| b.what.aura)
}

/// Auras entering under one player without being cast choose what they enchant (CR 303.4f), several players' in turn order (CR
/// 101.4, `ops::players_in_turn`); a choice made for one is no target (hexproof does not matter), and an Aura with nothing to enchant does not enter (CR 303.4g). A card an
/// effect puts there as an Aura (`EntersAs::aura`) is one as it enters. `entering` is all that moves with them.
pub fn choose_aura_hosts(cx: &mut Cx, moves: &mut Vec<ops::Moving>, entering: &[ObjectId]) -> R<()> {
    let auras: Vec<usize> = (0..moves.len()).filter(|&i| enters_as_aura(cx, &moves[i])).collect();
    if auras.is_empty() {
        return Ok(());
    }
    let mut dropped = Vec::new();
    for i in auras {
        let Some(mut e) = moves[i].entering else { continue };
        // Judged on the Aura as it would be on the battlefield (CR 614.12): its enchant abilities as the layers leave them,
        // and a creature card an effect returns as an Aura enchantment no creature.
        let prospective = ops::as_it_would_exist(cx, &e);
        // Only an Aura entering chooses, or stays where it is with nothing to enchant (CR 303.4f-g): an Aura card the effect
        // puts there as a non-Aura (Takklemaggot's "as a non-Aura enchantment") is no Aura as it enters, and enters unattached.
        if !prospective.chars.has_subtype(Subtype::Aura) {
            continue;
        }
        // One that can't enter stays where it is (`ops::entry_forbidden`: under a player who has left the game, CR 800.4b; kept
        // out by a static ability, CR 614.17d), and nothing is chosen for it.
        if ops::entry_forbidden(cx, &e) {
            continue;
        }
        let hosts = aura_hosts(cx, moves[i].id, &prospective, e.controller, prospective.mana_value, entering);
        let chosen = match choose_among_hosts(cx, moves[i].id, e.controller, hosts)? {
            HostChoice::None => {
                dropped.push(i);
                continue;
            }
            HostChoice::Unanswered => continue,
            HostChoice::Host(host) => host,
        };
        e.attach = chosen.object();
        e.attach_player = chosen.player();
        moves[i].entering = Some(e);
    }
    dropped.sort_unstable();
    for i in dropped.into_iter().rev() {
        moves.remove(i);
    }
    Ok(())
}

/// A permanent spell that is no Aura spell resolving, its entry prepared: if it enters as an Aura all the same, a copy of one, its
/// controller chooses what it enchants (CR 303.4f, `choose_aura_hosts`). False with nothing it could enchant: the spell is put
/// into its owner's graveyard instead of entering (CR 303.4g).
pub(crate) fn resolving_as_aura(cx: &mut Cx, entering: &mut cantrip_api::Entering) -> R<bool> {
    let mut moves = vec![ops::Moving { entering: Some(*entering), ..ops::Moving::to(entering.object, cantrip_state::Zone::BATTLEFIELD) }];
    choose_aura_hosts(cx, &mut moves, &[entering.object])?;
    let Some(entry) = moves.first().and_then(|m| m.entering) else { return Ok(false) };
    *entering = entry;
    Ok(true)
}

/// What `choose_among_hosts` came to: no legal host, one chosen, or a question the player left unanswered.
pub(crate) enum HostChoice {
    None,
    Unanswered,
    Host(Target),
}

/// The host an Aura entering without being cast enchants (CR 303.4f): the only one there is without asking, otherwise the one its
/// controller chooses (no target, so hexproof does not matter). No host at all means it does not enter (CR 303.4g).
pub(crate) fn choose_among_hosts(cx: &mut Cx, aura: ObjectId, controller: PlayerId, hosts: Vec<Target>) -> R<HostChoice> {
    Ok(match hosts.len() {
        0 => HostChoice::None,
        1 => HostChoice::Host(hosts[0]),
        _ => {
            let ask = RequestKind::ChooseTarget { replacing: None, ability: None, label: "", slot_player: None, together: None,
                source: aura,
                purpose: Purpose::Attach,
                candidates: hosts,
                optional: false,
                least: 1,
                count: 1,
                any_number: false, obliged: None,
            };
            match cx.ask_told(controller, ask)? {
                Answer::Targets(t) if t.len() == 1 => HostChoice::Host(t[0]),
                // All it could enchant left with a player who left as this was asked (CR 800.4a, 303.4g).
                Answer::Targets(_) => HostChoice::None,
                _ => HostChoice::Unanswered,
            }
        }
    })
}
