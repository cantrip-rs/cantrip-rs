//! What lets a player play a card, and what forbids it (CR 601.3, 305.1): permissions, play rules, the ways and alternative costs
//! permanents give, timing and flash, and what each gives the spell that is cast by it.

use cantrip_api::*;

use crate::{Cx, static_rules};
use crate::actions::sorcery_timing;
use crate::cast::as_cast::{
    as_though_flash, as_though_flash_judged, ask_as_though_flash, AsSpell, flash_permissions_as_cast, QueryAsFace, spell_chars, WithWords, WithX,
};
use crate::layers;

/// The permissions `player` holds to play `card` from where it is (CR 601.3, 305.1), each its own: two that would both let
/// it be played are two ways of playing it, and the player chooses which is used (CR 601.2b).
pub fn permissions_for<'a>(cx: &'a Cx, card: ObjectId, player: PlayerId) -> impl Iterator<Item = &'a PlayPermission> + 'a {
    cx.s().permissions.iter().filter(move |p| p.player == player && cx.s().permission_covers(p, card) && permission_stands(cx, p, player))
}

/// Uses up the "a card" permission (`Playable::ExiledWith { one: true }`) that `player` plays or casts `card` by, as it is
/// played and while the card is still where the permission covers it: one card is all it lets be played. Of two that are
/// the same - two of one ability's triggers - one is used. Of "one of those cards" and "up to two of those cards" (`PlayGrant::among`)
/// one of the number is used up, and with the last of it the permissions for the others of the group end.
pub(crate) fn use_up_permission(cx: &mut Cx, card: ObjectId, player: PlayerId, by: Option<Grant>) {
    let Some(by) = by else { return };
    let s = cx.s();
    let mut named = s.permissions.iter().filter(|p| p.player == player && p.by == by && s.permission_covers(p, card));
    if let Some(among) = named.find_map(|p| p.grant.among) {
        cx.st().permission_group_played(among, player, card);
        return;
    }
    let Some(at) = s.permissions.iter().position(|p| {
        matches!(p.what, Playable::ExiledWith { one: true, .. }) && p.player == player && p.by == by && s.permission_covers(p, card)
    }) else {
        return;
    };
    let mut i = s.permissions.len();
    cx.st().permissions_retain(|_| {
        i -= 1;
        i != at
    });
}

/// Uses up the way a resolved spell or ability gave `player` to play one card (`EffectKind::LastingWay { once: true }`), once a
/// card has been played or cast `by` it (CR 611.2a): one effect of the source's at a time, only one that gave it to `player`, and
/// one of those `by` names (`Grant::nth`).
pub(crate) fn use_up_lasting_way(cx: &mut Cx, by: Option<Grant>, player: PlayerId) {
    let Some(by) = by else { return };
    let Some(k) = by.ability.as_lasting_way() else { return };
    let Some(what) = cx.cards().get(by.ability.card).lasting_ways.get(k) else { return };
    let effects = lasting_way_effects(cx.s(), what, by, player);
    let used = effects.into_iter().find(|&(at, _)| matches!(cx.s().effects[at].kind, EffectKind::LastingWay { once: true, .. }));
    if let Some((at, _)) = used {
        let keep: Vec<bool> = (0..cx.s().effects.len()).map(|i| i != at).collect();
        cx.st().effects_keep(&keep);
        cx.state_changed();
    }
}

/// Whether a permission lets `player` play its card now, as far as its own terms say (CR 601.3, 305.1): not on the turn it
/// was given if it is for a later turn (CR 702.185a), only while its condition holds (CR 611.2), and only while a "for as
/// long as you control" duration does (CR 611.2b; one that lapsed mid-resolution has not been dropped yet).
pub(crate) fn permission_stands(cx: &Cx, p: &PlayPermission, player: PlayerId) -> bool {
    !(p.grant.later_turns && p.turn == cx.s().turn.number)
        && p.grant.when.is_none_or(|when| play_condition_holds(cx, player, when))
        && cx.s().permission_lasts(p)
        && !permission_taken(cx.cards(), cx.s(), &cx.g.log, p)
}

/// Whether `p` is an ability its card was given (`PlayGrant::is_an_ability`) that a newer "loses all abilities" effect has taken
/// from the card (CR 613.7: Yixlid Jailer after Past in Flames, or after Kethis, the Hidden Hand's ability). A permission that is no ability of the card stays.
pub fn permission_taken(cards: &CardTable, s: &GameState, log: &[Record], p: &PlayPermission) -> bool {
    p.grant.is_an_ability() && p.what.card().is_some_and(|card| layers::given_ability_lost(cards, s, log, card, p.timestamp))
}

/// Whether the condition on a permission to play holds now (CR 611.2): asked of the history of this turn, which no later
/// event can change, so it is a creature as it was declared that counts, dead, changed or taken since; "you attacked" is
/// the declaring player's, the active player (CR 506.2, 508.1).
fn play_condition_holds(cx: &Cx, player: PlayerId, when: PlayCondition) -> bool {
    match when {
        PlayCondition::AttackedWithThisTurn(kind) => cx.history().attacked_with(player).any(|a| a.chars(cx).has_subtype(kind)),
        PlayCondition::ControlsSubtype(kind) => {
            cx.s().battlefield().iter().any(|&id| cx.s().obj(id).controller == player && cx.chars(id).has_subtype(kind))
        }
        PlayCondition::PutCounterOnThisTurn(object, kind) => cx
            .history()
            .select(EventQuery::kind(EventMask::COUNTERS).object(object).this_turn())
            .any(|r| matches!(r.event, Event::CountersPut { object: o, kind: k, by, .. } if o == object && k == kind && by == player)),
        PlayCondition::AttackedWithThis(object) => cx.history().attacked_with(player).any(|a| a.attacker == object),
        PlayCondition::AttackedWithAtLeastThisTurn(count) => cx.history().creatures_attacked_with(player) >= usize::from(count),
        PlayCondition::AttackedWithACommanderThisTurn => cx.history().attacked_with(player).any(|a| a.was_commander(cx)),
        PlayCondition::AttackedWithATokenThisTurn => cx.history().attacked_with(player).any(|a| a.was_token(cx)),
        // "During your turn" (CR 500.1): the player is the turn's active player, asked as the card would be cast.
        PlayCondition::DuringYourTurn => cx.s().turn.active == player,
        // Asked before the card itself is cast (CR 601.2i), so a spell cast is another spell.
        PlayCondition::CastASpellThisTurn => cx.history().casts_by(player).next().is_some(),
    }
}

/// The effects that let `player` play lands and cast spells from their graveyard now (`EffectKind::PlayFromGraveyard`:
/// Yawgmoth's Will), and with `spells` those that let them cast spells from there but not play lands
/// (`EffectKind::CastFromGraveyard`: Forgotten Cellar), each as the `Grant` a play or cast by it is made by: the spell or
/// permanent whose effect it is. Two are two permissions, each its own option. Nothing is allocated while there is none.
pub(crate) fn graveyard_play(cx: &Cx, player: PlayerId, spells: bool) -> Vec<Grant> {
    cx.s()
        .effects
        .iter()
        .filter(|e| e.controller == player && (e.kind == EffectKind::PlayFromGraveyard || spells && e.kind == EffectKind::CastFromGraveyard))
        .map(|e| Grant::new(e.source, AbilityRef::spell(cx.s().obj(e.source).card)))
        .collect()
}

/// The players whose hands an effect lets `player` play lands and cast spells from now (`EffectKind::PlayFromHandOf`: Sen
/// Triplets), each with the `Grant` a play or cast by it is made by, as `graveyard_play`'s.
pub(crate) fn hand_play(cx: &Cx, player: PlayerId) -> Vec<(PlayerId, Grant)> {
    cx.s()
        .effects
        .iter()
        .filter(|e| e.controller == player)
        .filter_map(|e| match e.kind {
            EffectKind::PlayFromHandOf(owner) => Some((owner, Grant::new(e.source, AbilityRef::spell(cx.s().obj(e.source).card)))),
            _ => None,
        })
        .collect()
}

/// The players whose library's top card an effect lets `player` play now (`EffectKind::PlayFromLibraryTopOf`: Xanathar, Guild
/// Kingpin), each with the `Grant` a play or cast by it is made by, as `graveyard_play`'s, and the terms a cast by it has. Two
/// effects of one source that say the same are one permission.
pub(crate) fn library_top_play(cx: &Cx, player: PlayerId) -> Vec<(PlayerId, Grant, PlayGrant)> {
    let mut tops = Vec::new();
    for e in cx.s().effects.iter().filter(|e| e.controller == player) {
        if let EffectKind::PlayFromLibraryTopOf { owner, any_color } = e.kind {
            let top = (owner, Grant::new(e.source, AbilityRef::spell(cx.s().obj(e.source).card)), PlayGrant { any_color, ..PlayGrant::CAST });
            if !tops.contains(&top) {
                tops.push(top);
            }
        }
    }
    tops
}

/// The play rules that apply to `player` now (`CardDef::play_rules`), each with the permanent whose rule it is: those of the
/// permanents they control and of the emblems they have (CR 114.4), that have not lost their abilities (CR
/// 613.1f). A rule under "as long as" (`PlayRule::While`) applies only while its condition holds for its permanent: a
/// Case's "Solved - [static ability]" (CR 702.169b). A Room's are those of its unlocked doors: a locked door has no rules
/// text (CR 709.5). Then the play rules the permanents they control were given (`AbilityDef::PlayRule`, CR 613.1f): each
/// one the permanent has among its abilities once layer 6 is done, so one a later "loses all abilities" took is gone (CR
/// 613.7) and one given after it stays; looked for only while one might have been given
/// (`layers::play_rules_given_possible`). Last, the play rules resolved effects gave the player (`EffectKind::PlayerPlayRule`,
/// CR 611.2a), each named by its `AbilityRef::delayed` with the effect's source: about the player, whatever the source is now.
pub fn each_play_rule(q: &dyn Query, cards: &CardTable, player: PlayerId, mut f: impl FnMut(ObjectId, &'static PlayRule)) {
    each_play_rule_named(q, cards, player, |source, _, rule| f(source, rule));
}

/// `each_play_rule`, each rule with the `AbilityRef` that names it (`AbilityRef::play_rule`: the card that has it, a Room's
/// door for a door's, and its place among that card's rules, those under a `While` counted whether or not it holds; a given
/// one by its `AbilityRef::delayed`, as it is among the permanent's abilities), which a `Grant` names it by.
pub fn each_play_rule_named(q: &dyn Query, cards: &CardTable, player: PlayerId, mut f: impl FnMut(ObjectId, AbilityRef, &'static PlayRule)) {
    #[allow(clippy::too_many_arguments)]
    fn walk(q: &dyn Query, cards: &CardTable, player: PlayerId, source: ObjectId, card: CardId, rules: &'static [PlayRule], k: &mut usize, holds: bool, f: &mut impl FnMut(ObjectId, AbilityRef, &'static PlayRule)) {
        for rule in rules {
            match rule {
                PlayRule::While(condition, inner) => {
                    // Asked as the ability it is the condition of: its rules', by the number the first of them has.
                    let ability = AbilityRef::play_rule(card, *k);
                    let holds = holds && condition(q, &play_rule_asker(q, cards, player, Grant::new(source, ability)));
                    walk(q, cards, player, source, card, inner, k, holds, f);
                }
                other => {
                    if holds {
                        f(source, AbilityRef::play_rule(card, *k), other);
                    }
                    *k += 1;
                }
            }
        }
    }
    // Each rule's own text, whatever ability is being asked or resolved meanwhile.
    let _others = q.others_text();
    let s = q.state();
    if cards.any_play_rules {
        // Of the command zone, the emblems alone: a commander's play rules function on the battlefield (CR 113.6).
        let emblems = s.zone(Zone::COMMAND).iter().filter(|&&id| cards.is_emblem(s.obj(id)));
        for &id in s.battlefield().iter().chain(emblems) {
            let obj = s.obj(id);
            if obj.controller != player || !cards.texts(s, obj).any(|c| cards.play_rules[c.0 as usize]) || q.lost_all_abilities(id) {
                continue;
            }
            // A merged permanent has its other components' play rules too (CR 702.140e), and a Room its unlocked doors'
            // (CR 709.5), each named by its own card.
            for card in cards.texts(s, obj) {
                walk(q, cards, player, id, card, cards.get(card).play_rules, &mut 0, true, &mut f);
            }
        }
    }
    if layers::play_rules_given_possible(cards, s) {
        for &id in s.battlefield() {
            if s.obj(id).controller != player {
                continue;
            }
            for ability in q.chars(id).abilities.into_iter().flatten().filter(|a| a.is_delayed()) {
                if let AbilityDef::PlayRule(given) = cards.ability(ability) {
                    f(id, ability, &given.rule);
                }
            }
        }
    }
    for e in &s.effects {
        if let EffectKind::PlayerPlayRule(ability) = e.kind
            && e.controller == player
            && let AbilityDef::PlayRule(given) = cards.ability(ability)
        {
            f(e.source, ability, &given.rule);
        }
    }
}

/// `player` asking as the play rule `g` names, of a permanent they control or an effect about them.
pub(crate) fn play_rule_asker(q: &dyn Query, cards: &CardTable, player: PlayerId, g: Grant) -> Asker {
    Asker { asks: Asking::Ability(AbilityInstance::new(g.ability, grant_acquired(q, cards, g))), source: g.object, controller: player, by: None }
}

/// Whether `player` reveals each card they draw (`PlayRule::RevealsCardsDrawn`), by a rule of any player's permanent.
pub(crate) fn reveals_cards_drawn(q: &dyn Query, cards: &CardTable, player: PlayerId) -> bool {
    let mut reveals = false;
    for controller in q.state().apnap() {
        each_play_rule_named(q, cards, controller, |source, ability, rule| {
            if let PlayRule::RevealsCardsDrawn(applies) = rule {
                reveals = reveals || applies(q, &play_rule_asker(q, cards, controller, Grant::new(source, ability)), player);
            }
        });
    }
    reveals
}

/// The timestamp of the effect of `source`'s play rule or way `ability` (CR 613.7a): its permanent's, or for one it was given
/// (`AbilityDef::PlayRule`, `AbilityDef::GrantedWay`), the later of that and the timestamp of what gave it - the latest, where it was given twice. A
/// resolved effect's grant is the layers' (`layers::effect_grants`), those a later "loses all abilities" effect took left out
/// (CR 613.7): the giver linked abilities know (`layers::ability_givers`) is none for a grant by the permanent's
/// own effect printed in its own text (CR 607.1a, Nog's), whose timestamp is still the effect's. A static ability's grant
/// is its giver's.
fn rule_timestamp(cards: &CardTable, s: &GameState, log: &[Record], source: ObjectId, ability: AbilityRef) -> u32 {
    let own = s.obj(source).timestamp;
    if !ability.is_delayed() {
        return own;
    }
    let granted = layers::effect_grants(own, s.effects.iter().filter(|e| e.affected == source), |a| a == ability);
    if let Some(stamp) = granted.iter().map(|&(stamp, _, _)| stamp).max() {
        return stamp;
    }
    let chars = layers::chars(cards, s, log, source);
    let givers = layers::ability_givers(cards, s, log, source);
    chars
        .abilities
        .iter()
        .zip(givers)
        .filter(|(a, _)| **a == Some(ability))
        .map(|(_, giver)| own.max(giver.timestamp))
        .max()
        .unwrap_or(own)
}

/// The play rule an `AbilityRef::play_rule` names, or the given one an `AbilityRef::delayed` names (`AbilityDef::PlayRule`),
/// read from its card whatever holds now.
pub(crate) fn play_rule_at(cards: &CardTable, ability: AbilityRef) -> Option<&'static PlayRule> {
    fn find(rules: &'static [PlayRule], k: &mut usize, want: usize) -> Option<&'static PlayRule> {
        for rule in rules {
            match rule {
                PlayRule::While(_, inner) => {
                    if let Some(found) = find(inner, k, want) {
                        return Some(found);
                    }
                }
                other => {
                    if *k == want {
                        return Some(other);
                    }
                    *k += 1;
                }
            }
        }
        None
    }
    if ability.is_delayed() {
        return match cards.ability(ability) {
            AbilityDef::PlayRule(given) => Some(&given.rule),
            _ => None,
        };
    }
    find(cards.get(ability.card).play_rules, &mut 0, ability.as_play_rule()?)
}

/// What `player`'s permanents and the effects in force let them do about land plays (CR 305.2) and the top of their
/// library (CR 305.1, 601.3).
#[derive(Clone, Default)]
pub(crate) struct LandRules {
    /// The land plays beyond the one: the static abilities' - another player's too, where it says "each player" - and the
    /// effects' together (CR 305.2).
    pub(crate) extra: u32,
    /// No limit to the land plays.
    pub(crate) unlimited: bool,
    /// What lets lands be played from the graveyard, each its own permission (Icetill Explorer's rule, Yawgmoth's Will).
    pub(crate) graveyard: Vec<Grant>,
    /// What lets lands be played from the top of the library, each its own (Bolas's Citadel; Case of the Locked Hothouse,
    /// solved).
    pub(crate) top_lands: Vec<Grant>,
}

pub(crate) fn land_rules(cx: &Cx, player: PlayerId) -> LandRules {
    // "Until end of turn, you may play lands and cast spells from your graveyard" (CR 305.1, 601.3): Yawgmoth's Will.
    let mut rules = LandRules { graveyard: graveyard_play(cx, player, false), ..LandRules::default() };
    each_play_rule_named(cx, cx.cards(), player, |source, ability, rule| match rule {
        PlayRule::ExtraLandPlays(n) | PlayRule::PlayersExtraLandPlays(n) => rules.extra += *n as u32,
        PlayRule::AnyNumberOfLandPlays => rules.unlimited = true,
        PlayRule::HandForetell | PlayRule::EchoForNothing | PlayRule::OpponentsAdditionalVillainousChoices(_) => {}
        // About cards being drawn, not land plays: Booby Trap.
        PlayRule::RevealsCardsDrawn(_) => {}
        PlayRule::LandsFromGraveyard => {
            rules.graveyard.push(Grant::new(source, ability));
        }
        // Spells for a cost added to their own, or that gain an ability: a land is played, not cast (CR 305.1).
        PlayRule::LibraryTopSpellsFor(..) | PlayRule::LibraryTopSpellsGaining(..) => {}
        PlayRule::LibraryTop | PlayRule::LibraryTopLands => {
            rules.top_lands.push(Grant::new(source, ability));
        }
        PlayRule::HandRevealed(_) | PlayRule::RevealFirstDraw | PlayRule::MayRevealFirstDraw | PlayRule::AdditionalVotes(_) | PlayRule::MultipleVotes(_) | PlayRule::DevotionIncreased(_) | PlayRule::LibraryTopSpells(..) | PlayRule::MaximumHandSize(_) | PlayRule::MaximumHandSizeOf(..) | PlayRule::MaximumHandSizeIncreased(_) | PlayRule::MaximumHandSizeReducedOf(..) | PlayRule::LookAtLibraryTop | PlayRule::LibraryTopPlot | PlayRule::LookAtFaceDown(_) | PlayRule::RevealLibraryTop | PlayRule::PlayersRevealLibraryTop | PlayRule::While(..) => {}
    });
    // "Each player may play an additional land on each of their turns" (CR 305.2): another player's permanent says so of
    // this one too. Whose turn it is is not asked here: nobody plays a land on another player's turn (CR 305.3).
    for controller in cx.s().apnap().filter(|&p| p != player) {
        each_play_rule(cx, cx.cards(), controller, |_, rule| {
            if let PlayRule::PlayersExtraLandPlays(n) = rule {
                rules.extra += *n as u32;
            }
        });
    }
    // "You may play an additional land this turn" (CR 305.2, 611.2c): an effect a resolved spell or ability made, added to
    // the rest - the number a player can play is the sum of everything that increases it.
    for e in &cx.s().effects {
        if let EffectKind::ExtraLandPlays(n) = e.kind
            && e.controller == player
        {
            rules.extra += n;
        }
    }
    rules
}

/// `player`'s maximum hand size (CR 402.2), `None` when they have no maximum: seven unless an effect says otherwise - a
/// permanent they control, an emblem they have (CR 114.4), a permanent anyone controls that names them (Cursed Rack's
/// chosen player), or an effect a resolved spell made. They apply in timestamp order (CR 613.11, 613.7): one that sets the
/// maximum replaces what the earlier ones left, one that increases it (Trusted Advisor) adds to it,
/// one that reduces it (Thought Devourer, Inspired Idea) takes from it, and no maximum stays none. Less than zero at the end is a maximum of
/// zero (CR 107.1b), but only there: a later increase first makes up what the reductions took beyond zero.
pub fn maximum_hand_size(cx: &Cx, player: PlayerId) -> Option<u32> {
    enum Says {
        Is(Option<u32>),
        ChangedBy(i64),
    }
    let mut effects: Vec<(u32, Says)> = Vec::new();
    for e in &cx.s().effects {
        let says = match e.kind {
            EffectKind::MaximumHandSize(maximum) => Says::Is(maximum),
            EffectKind::MaximumHandSizeReduced(by) => Says::ChangedBy(-i64::from(by)),
            _ => continue,
        };
        if e.controller == player {
            effects.push((e.timestamp, says));
        }
    }
    // Each player's permanents: "your maximum hand size" of `player`'s own, and of anyone's a rule that names `player`.
    for controller in cx.s().seats() {
        each_play_rule_named(cx, cx.cards(), controller, |source, ability, rule| {
            let says = match *rule {
                PlayRule::MaximumHandSize(maximum) if controller == player => Says::Is(maximum),
                PlayRule::MaximumHandSizeIncreased(by) if controller == player => Says::ChangedBy(i64::from(by)),
                PlayRule::MaximumHandSizeReducedOf(applies, by) => {
                    let asker = play_rule_asker(cx, cx.cards(), controller, Grant::new(source, ability));
                    if !applies(cx, &asker, player) {
                        return;
                    }
                    Says::ChangedBy(-i64::from(by))
                }
                PlayRule::MaximumHandSizeOf(applies, maximum) => {
                    let asker = play_rule_asker(cx, cx.cards(), controller, Grant::new(source, ability));
                    if !applies(cx, &asker, player) {
                        return;
                    }
                    Says::Is(maximum(cx, &asker))
                }
                _ => return,
            };
            effects.push((rule_timestamp(cx.cards(), cx.s(), &cx.g.log, source, ability), says));
        });
    }
    // A stable sort: of two with one timestamp, the one found later applies later.
    effects.sort_by_key(|&(timestamp, _)| timestamp);
    // Before any of them, the player's own: seven, or what a variant set (CR 402.2, 902.5b).
    let own = Some(i64::from(cx.s().player(player).maximum_hand_size));
    let maximum = effects.iter().fold(own, |maximum, (_, says)| match says {
        Says::Is(set) => set.map(i64::from),
        Says::ChangedBy(by) => maximum.map(|m| m + by),
    })?;
    Some(maximum.clamp(0, i64::from(u32::MAX)) as u32)
}

/// Whether `player` may look at the top card of `owner`'s library any time (CR 401.2). Of their own: a permanent they control says
/// so (Bolas's Citadel, Mystic Forge, Case of the Locked Hothouse once solved), or a resolved effect gave them that rule (Gwenom,
/// Remorseless). Of another player's: a resolved effect about that library says so (`EffectKind::LookAtLibraryTopOf`).
pub fn may_look_at_library_top(q: &dyn Query, cards: &CardTable, player: PlayerId, owner: PlayerId) -> bool {
    let mut may = q.state().effects.iter().any(|e| e.kind == EffectKind::LookAtLibraryTopOf(owner) && e.controller == player);
    if may || owner != player {
        return may;
    }
    each_play_rule(q, cards, player, |_, rule| may |= matches!(rule, PlayRule::LookAtLibraryTop));
    may
}

/// Whether `player` may look at `id`, a face-down permanent on the battlefield, as a rule says (CR 708.5,
/// `PlayRule::LookAtFaceDown`): a permanent they control (Found Footage's "you may look at face-down creatures your
/// opponents control any time") or a resolved effect that gave them the rule (Lumbering Laundry's "until end of turn"),
/// each asking of the permanent as it is now. Not one on the stack: a spell cast face down stays its controller's
/// alone to see (the rulings of both cards).
pub fn may_look_at_face_down(q: &dyn Query, cards: &CardTable, player: PlayerId, id: ObjectId) -> bool {
    let o = q.state().obj(id);
    if !o.face_down || !o.zone.is(ZoneKind::Battlefield) {
        return false;
    }
    let mut may = false;
    each_play_rule_named(q, cards, player, |source, ability, rule| {
        if let PlayRule::LookAtFaceDown(passes) = rule {
            may = may || passes(q, &play_rule_asker(q, cards, player, Grant::new(source, ability)), id);
        }
    });
    may
}

/// The spells `player` could begin to cast: from hand by its mana cost or an alternative cost, from a graveyard by a
/// cost that casts it from there (flashback). `instants` picks the instant-speed pass or the sorcery-speed one.
/// "Each player can't cast more than N spells each turn" (CR 101.2): the smallest limit any permanent on the
/// battlefield imposes. A restriction takes precedence over the permission to cast.
fn cast_limit(cx: &Cx) -> Option<u8> {
    if !cx.cards().any_cast_limit {
        return None;
    }
    // The permanents with a limit, in battlefield order (`layers::rule_sources`).
    layers::rule_sources(cx.cards(), cx.s(), RuleList::CastLimit.bit(), false)
        .into_iter()
        // Every rules text a permanent has: a merged permanent's other components' too (CR 702.140e), the face up (CR 712.6c-e).
        .flat_map(|id| cx.cards().texts(cx.s(), cx.s().obj(id)).map(move |card| (id, cx.card(card).cast_limit)))
        // A permanent that has lost all its abilities limits nothing (CR 613.1f).
        .filter(|&(id, n)| n > 0 && !cx.lost_all_abilities(id))
        .map(|(_, n)| n)
        .min()
}

/// The zones from which anything forbids `player` to cast a spell now, whatever the spell is (CR 101.2, 601.3): a static
/// ability that bars them from casting (Jennifer Walters) or from casting from some zones (Drannith Magistrate), an effect
/// that does (Avatar's Wrath), or a limit on the spells each player may cast in a turn (Archon of Emeria) already reached,
/// which bars every zone. Asked of every cast alike, whether it is begun with priority or as an effect resolves, with the
/// zone the card is in as it is begun, whose it is included (CR 601.2a, 400.3: a card in another player's hand is in that
/// player's hand); a copy of a card is cast from the zone it is created in (CR 707.12).
pub(crate) fn cast_barred(cx: &Cx, player: PlayerId) -> static_rules::CastBarred {
    if cast_limit(cx).is_some_and(|limit| cx.history().casts_by(player).count() >= limit as usize) {
        return static_rules::CastBarred::ALL;
    }
    static_rules::cast_barred(cx, player)
}

/// Whether the card `asker.source`, to be cast as `face`, may be begun to be cast now as far as that card goes (CR 601.3): its
/// own restriction on when it may be cast ("Cast this spell only ...") allows it, and no resolved rule forbids its caster,
/// `asker.controller`, to play that card (`static_rules::play_forbidden`: Firestorm Phoenix's "that player ... can't play it",
/// CR 101.2). Asked of every cast alike, with priority or as an effect resolves.
pub(crate) fn cast_only_if_met(cx: &Cx, face: &'static CardDef, asker: &Asker) -> bool {
    face.cast_only_if.is_none_or(|only_if| only_if(cx, asker)) && !static_rules::play_forbidden(cx, cx.cards(), asker.source, asker.controller)
}

/// One static ability of a permanent on the battlefield, of a kind its card lists apart from its `abilities`: a way it
/// gives cards to be cast (`GrantedWay`), a permission to cast cards in exile (`ExileCast`), an alternative cost it gives
/// spells (`SpellAlternative`). With the permanent, its controller ("you") and the `Grant` an action made by it names it by.
#[derive(Clone, Copy)]
pub(crate) struct Given<T: 'static> {
    pub(crate) source: ObjectId,
    pub(crate) controller: PlayerId,
    pub(crate) grant: Grant,
    /// Which instance of the ability it is (CR 113.2c, `grant_acquired`): what "once each turn" is counted for.
    pub(crate) acquired: Acquired,
    pub(crate) what: &'static T,
    /// How the ability is linked (CR 607.1), where it is one of a merged permanent's components other than the one it has
    /// now (CR 702.140e): that component's card's.
    by: Option<Linked>,
    /// The words of the text that made it, for one a resolved spell or ability made (`EffectKind::SpellAlternative`, CR
    /// 612.1, 608.2h): read in place of its source's own. None for a static ability, whose text is read as it is now.
    words: Option<Words>,
    /// The one player whose graveyard it reaches, where the effect that gave it names one (`EffectKind::LastingWay`).
    whose: Option<PlayerId>,
}

impl<T> Given<T> {
    pub(crate) fn asker(&self) -> Asker {
        Asker { asks: Asking::Ability(AbilityInstance::new(self.grant.ability, self.acquired)), source: self.source, controller: self.controller, by: self.by }
    }
}

impl Given<GrantedWay> {
    /// Runs `f`, which asks this way's own functions, with the text they read: a way a resolved spell or ability gave reads its
    /// source's through the words it was made with (CR 612.1, 611.2c), whatever became of that text since. Each resolution makes an
    /// effect of its own (CR 611.2a), and those of one source that do the same to what is cast by them are offered as one way
    /// (`granted_ways_of`), so it lets what any of them does: where `f` finds nothing in the words of the first, it is asked in
    /// those of each other (Liliana, Untouched by Death's "Zombie" and, changed before she is used again this turn, "Elf").
    pub(crate) fn reads<R>(&self, q: &dyn Query, f: impl Fn(&dyn Query) -> Option<R>) -> Option<R> {
        let Some(first) = self.words else { return f(q) };
        let read = |words| f(&WithWords { q, source: self.source, words, into: Target::None, value: 0, player: None });
        read(first).or_else(|| {
            let others = lasting_way_effects(q.state(), self.what, self.grant, self.controller);
            others.into_iter().map(|(_, words)| words).filter(|&words| words != first).find_map(read)
        })
    }

    /// Whether this way is an ability it gives `card` in a graveyard (flashback, escape: `GrantedWay::gives_ability`) that a newer
    /// "loses all abilities" effect has taken from it (CR 613.7, `layers::given_ability_lost`: Yixlid Jailer after Return the Past).
    fn taken_from(&self, q: &dyn Query, card: ObjectId) -> bool {
        let (cards, s, log) = (q.card_table(), q.state(), q.events());
        if !self.what.gives_ability() || !layers::given_ability_lost(cards, s, log, card, 0) {
            return false;
        }
        let given = match self.words {
            // Each resolution's effect has its own timestamp, and one still there is enough.
            Some(_) => lasting_way_effects(s, self.what, self.grant, self.controller).into_iter().map(|(at, _)| s.effects[at].timestamp).max().unwrap_or(0),
            None => rule_timestamp(cards, s, log, self.source, self.grant.ability),
        };
        layers::given_ability_lost(cards, s, log, card, given)
    }

    /// The cost `player` may cast or play `card` for by this way now (`usable_cost`), in the words of its text (`reads`): none for a
    /// card outside the one graveyard it reaches, where it names one (`whose`).
    pub(crate) fn usable_cost(&self, q: &dyn Query, card: ObjectId, player: PlayerId) -> Option<Cost> {
        if self.whose.is_some_and(|whose| q.state().obj(card).zone != Zone::graveyard(whose)) || self.taken_from(q, card) {
            return None;
        }
        self.reads(q, |q| usable_cost(self.what, q, &self.asker(), card, player))
    }
}

/// Which instance of the static ability `g` names its object has now (CR 113.2c), as `layers::acquired_instance` knows any
/// other ability: one of the text the object has is that text's - its own, or each copy effect's anew (CR 707.2,
/// `GameState::copy_acquired`) - and one it was given (`AbilityRef::is_delayed`) is the effect's that gave it. What a resolved
/// spell or ability gave a player is no ability of the object.
pub(crate) fn grant_acquired(q: &dyn Query, cards: &CardTable, g: Grant) -> Acquired {
    let (s, a) = (q.state(), g.ability);
    if a.as_granted_way().or(a.as_exile_cast()).or(a.as_spell_alternative()).or(a.as_play_rule()).is_some() {
        return s.copy_acquired(g.object, cards.linked_card(a.card));
    }
    if !a.is_delayed() {
        return Acquired::OWN;
    }
    let chars = q.chars(g.object);
    match chars.abilities.iter().position(|&a| a == Some(g.ability)) {
        Some(slot) => layers::acquired_instance(cards, s, q.events(), g.object, &chars, slot).1,
        None => Acquired::OWN,
    }
}

impl Given<ExileCast> {
    /// Whether the permission lets `player` play `card` (`ExileCast::allows`), asked in its own text whatever ability is being
    /// asked or resolved meanwhile.
    pub(crate) fn allows(&self, q: &dyn Query, card: ObjectId, player: PlayerId) -> bool {
        let _others = q.others_text();
        (self.what.allows)(q, &self.asker(), card, player)
    }
}

/// Every one of a kind of listed static ability the permanents on the battlefield and the emblems in the command zone have
/// now (CR 114.4: an emblem's abilities function there, Tamiyo, Field Researcher's "You may cast spells from your hand
/// without paying their mana costs"), those of a permanent that has lost its abilities left out (CR 613.1f). Nothing is
/// allocated while nothing has one.
fn given<T>(
    cards: &CardTable,
    s: &GameState,
    log: &[Record],
    kind: RuleList,
    list: fn(&'static CardDef) -> &'static [T],
    name: fn(CardId, usize) -> AbilityRef,
) -> Vec<Given<T>> {
    let mut all = Vec::new();
    // Of the command zone, the emblems alone (`CardTable::is_emblem`): anything else there (a commander) has these abilities
    // function on the battlefield only (CR 113.6). Those of both whose texts list `kind`, in the order a walk of the
    // battlefield and the command zone finds them (`layers::rule_sources`).
    for id in layers::rule_sources(cards, s, kind.bit(), true) {
        let obj = s.obj(id);
        // A merged permanent's other components' are its own (CR 702.140e), each named by the card it is printed on.
        for (card, by) in cards.texts_linked(s, id) {
            let items = list(cards.get(card));
            if items.is_empty() || crate::layers::lost_all_abilities(cards, s, log, id) {
                continue;
            }
            let acquired = s.copy_acquired(id, cards.linked_card(card));
            for (k, what) in items.iter().enumerate() {
                all.push(Given { source: id, controller: obj.controller, grant: Grant::new(id, name(card, k)), acquired, what, by, words: None, whose: None });
            }
        }
    }
    all
}

/// The cost `player` may cast `card` for by a way a permanent gives it now (CR 118.9, 601.3): its cost, where its condition
/// holds (`GrantedWay::condition`: mayhem for a card discarded this turn, sneak in the declare blockers step).
fn usable_cost(way: &GrantedWay, q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let _others = q.others_text();
    if way.condition.is_some_and(|holds| !holds(q, asker, card, player)) {
        return None;
    }
    (way.cost)(q, asker, card, player)
}

/// `Query::has_granted_way`: a way a permanent or an emblem gives `card` that is an ability of the card's (`GrantedWay::gives_ability`),
/// from the zone the card is in, whose cost the card has there - asked with its owner as the one who would cast it, as "your
/// graveyard" and "your hand" are its owner's (CR 404.1, 402.1). Of a spell, the one it was cast by (CR 400.7g,
/// `EffectKind::GivenWay`), or an alternative cost given to it as the spell its caster cast (`spell_has_given_alternative`).
pub(crate) fn has_granted_way(q: &dyn Query, cards: &CardTable, card: ObjectId) -> bool {
    let obj = q.state().obj(card);
    let zone = obj.zone.kind();
    if zone == ZoneKind::Stack {
        // A copy was cast by nobody (CR 707.10), and from no zone.
        return q.state().effects.iter().any(|e| e.affected == card && matches!(e.kind, EffectKind::GivenWay(_)))
            || obj.cast_from.is_some() && {
                let caster = q.history().cast_of(card).map_or(obj.controller, |c| c.player);
                spell_has_given_alternative(q, cards, card, None, caster, None, None)
            };
    }
    let _others = q.others_text();
    granted_ways_of(cards, q.state(), q.events())
        .iter()
        .any(|w| w.what.gives_ability() && w.what.from == zone && w.reads(q, |q| (w.what.cost)(q, &w.asker(), card, obj.owner)).is_some() && !w.taken_from(q, card))
}

/// `Query::has_given_flashback`: flashback a permission to cast `card` is (`PlayGrant::flashback`), or a way a permanent or an
/// emblem gives it, asked as `has_granted_way` is.
pub(crate) fn has_given_flashback(q: &dyn Query, cards: &CardTable, card: ObjectId) -> bool {
    let s = q.state();
    let obj = s.obj(card);
    if !obj.zone.is(ZoneKind::Graveyard) {
        return false;
    }
    if s.permissions.iter().any(|p| p.grant.flashback && s.permission_covers(p, card) && s.permission_lasts(p) && !permission_taken(cards, s, q.events(), p)) {
        return true;
    }
    let _others = q.others_text();
    granted_ways_of(cards, s, q.events()).iter().any(|w| {
        w.what.kind == WayKind::Flashback && w.what.from == ZoneKind::Graveyard && w.reads(q, |q| (w.what.cost)(q, &w.asker(), card, obj.owner)).is_some() && !w.taken_from(q, card)
    })
}

/// `Query::has_granted_way` of `card` while a cast of it is judged (`judging_cast`), before it is made: as the spell it would
/// be, which has the ability given to its card that it is cast by and none other the card has where it is (CR 400.7g), so a
/// card Underworld Breach gives escape is judged without it where Yawgmoth's Will has it cast. `face`: the face it would be
/// cast as (`None`: the card itself), which what is given to spells is judged on (CR 601.3e): a legendary card cast face down
/// is no legendary spell Amazing Spider-Man gives web-slinging. `None` at any other time.
pub(crate) fn has_granted_way_as_cast(cx: &Cx, card: ObjectId, face: Option<CardId>) -> Option<bool> {
    let (way, player) = {
        let t = cx.g.spells_as_cast.borrow();
        if t.casting != Some(card) {
            return None;
        }
        (t.way, t.player)
    };
    Some(given_way_cast_by(cx, way, player, card).is_some() || spell_has_given_alternative(cx, cx.cards(), card, face, player, spell_chars(cx, card, face), None))
}

/// Whether a permanent gives `card`, as the spell `caster` casts, an alternative cost that is an ability of the spell's: "each
/// legendary spell you cast that's one or more colors has web-slinging {G}{W}{U}" (Amazing Spider-Man; CR 702.188a, 113.6d).
/// One a permanent lets its controller pay ("you may cast spells ... without paying their mana costs", Omniscience) is the
/// permanent's ability (`WayKind::Other`). `face`, `spell`: the face it would be cast as (`None`: as it is) and the
/// characteristics the spell would have, as `alternatives_for` reads them. `of`: the one keyword asked about, if one is. The spell
/// has the ability whether or not its cost may be paid now (`SpellAlternative::condition`).
pub(crate) fn spell_has_given_alternative(q: &dyn Query, cards: &CardTable, card: ObjectId, face: Option<CardId>, caster: PlayerId, spell: Option<Chars>, of: Option<WayKind>) -> bool {
    let mut given = spell_alternatives_of(cards, q.state(), q.events());
    given.retain(|a| of.map_or(a.what.kind != WayKind::Other, |kind| a.what.kind == kind));
    let judged = cards.get(face.unwrap_or(q.state().obj(card).card));
    !given.is_empty() && !alternatives_for(q, cards, &given, caster, card, judged, face.is_none(), spell, Asks::Ability).is_empty()
}

/// Whether `spell`, on the stack, has the keyword `kind`, which is a way to cast it: its own, on the face it is cast as (none for a
/// face-down spell, CR 708.2), or given to it as its controller's spell.
pub(crate) fn spell_has_way(cx: &Cx, spell: ObjectId, kind: WayKind) -> bool {
    has_way_of_its_own(cx, spell, kind) || spell_has_given_alternative(cx, cx.cards(), spell, None, cx.s().obj(spell).controller, None, Some(kind))
}

/// Runs `f`, which judges casts `player` may make of `card` by the way `by` names (`None`: by the rules, a permission of the
/// rules' or the effect that has it cast), with what it asks of the card asked of the spell it would be cast that way: the
/// layer effects the way gives it as it is cast (`GrantedWay::spell_effects`, Herald's Horn's "creature spells you cast of the
/// chosen type", CR 601.2f), and the ability the way is (CR 400.7g) - as the cast puts them on it (`give_way_spell_effects`).
pub(crate) fn judging_cast<T>(cx: &Cx, card: ObjectId, by: Option<Grant>, player: PlayerId, f: impl FnOnce() -> T) -> T {
    let way = way_of_spell(cx, cx.cards(), by, player);
    let set = |casting, way, player| {
        let mut t = cx.g.spells_as_cast.borrow_mut();
        (std::mem::replace(&mut t.casting, casting), std::mem::replace(&mut t.way, way), std::mem::replace(&mut t.player, player))
    };
    let (casting, outer, asked) = set(Some(card), way, player);
    let done = f();
    set(casting, outer, asked);
    done
}

/// The ways the permanents on the battlefield give cards in graveyards and hands to be cast (CR 604, 118.9): those their
/// cards print, and those they were given (`AbilityDef::GrantedWay`, CR 613.1f) - each one a permanent has among its
/// abilities once layer 6 is done, so one a later "loses all abilities" took is gone and one given after an older loss stays
/// (CR 613.7; Exploration Broodship's 8+ striation under an older Dress Down, CR 613.6, 722.2b), looked for only while one
/// might have been given (`layers::ways_given_possible`). Then those a resolved spell or ability gave a player for a duration
/// (`EffectKind::LastingWay`, CR 611.2a): the latter belong to the player, whatever has become of their source.
pub(crate) fn granted_ways_of(cards: &CardTable, s: &GameState, log: &[Record]) -> Vec<Given<GrantedWay>> {
    let mut all = given(cards, s, log, RuleList::GrantedWays, |d| d.granted_ways, AbilityRef::granted_way);
    if layers::ways_given_possible(cards, s) {
        for &id in s.battlefield() {
            let chars = layers::chars(cards, s, log, id);
            for (slot, ability) in chars.abilities.iter().enumerate().filter_map(|(slot, a)| a.filter(|a| a.is_delayed()).map(|a| (slot, a))) {
                let Some(what) = cards.get(ability.card).permanent_way(ability) else { continue };
                let grant = Grant::new(id, ability);
                // A way is offered once by the `Grant` that names it: the same way of the same card given to one permanent by two
                // effects would be two instances (CR 113.2c), which no printed card makes - a way is given only by its own card's
                // static ability to its own permanent.
                if !all.iter().any(|w| w.grant == grant) {
                    let acquired = layers::acquired_instance(cards, s, log, id, &chars, slot).1;
                    all.push(Given { source: id, controller: s.obj(id).controller, grant, acquired, what, by: None, words: None, whose: None });
                }
            }
        }
    }
    for e in &s.effects {
        if let EffectKind::LastingWay { card, index, player, words, whose, .. } = e.kind {
            let ability = AbilityRef::lasting_way(card, index as usize);
            let what = &cards.get(card).lasting_ways[index as usize];
            // Each activation of an ability makes its own effect. Those that do the same to what is cast by them are offered as one
            // way, which lets what any of them does, each in its own words (`Given::reads`); those that do something else are ways of
            // their own, and the player chooses which is used (CR 601.2b): The Tomb of Aclazotz's "is a Vampire" and, its text
            // changed before it is activated again this turn, "is a Zombie"; and Whispersteel Dagger's for each player it hit.
            let of_ability = || all.iter().filter(|w| (w.grant.object, w.grant.ability, w.controller) == (e.source, ability, player));
            if !of_ability().any(|w| w.whose == whose && w.words.is_some_and(|w| ways_alike(what, w, words))) {
                let grant = Grant { nth: of_ability().count() as u32, ..Grant::new(e.source, ability) };
                all.push(Given { source: e.source, controller: player, grant, acquired: Acquired::OWN, what, by: None, words: Some(words), whose });
            }
        }
    }
    all
}

/// The permissions the permanents on the battlefield give to cast cards in exile (CR 601.3, 604.1).
pub(crate) fn exile_casts_of(cards: &CardTable, s: &GameState, log: &[Record]) -> Vec<Given<ExileCast>> {
    let mut all = given(cards, s, log, RuleList::ExileCasts, |d| d.exile_casts, AbilityRef::exile_cast);
    // A card's own permission to cast it from its owner's graveyard is no permanent's to cast cards in exile by.
    all.retain(|c| c.what.from == ZoneKind::Exile);
    all
}

/// The permission a card in exile or in a graveyard gives itself there, "you may cast this card from exile" (Khan, Vengeful
/// Heart) or "you may cast this card from your graveyard by discarding a card in addition to paying its other costs" (Alien
/// Symbiosis) (CR 113.6e-f, 601.3): a static ability that functions while the card is in that zone, so it is read off the
/// card there - each entry whose `from` is the zone the card is in - where `given` reads only the battlefield's and the
/// emblems' - with the card's controller (its owner, CR 108.4a) as "you" and the card as the object the grant is made by, so
/// the permission is the card's own and not another card's in exile (`named_exile_cast` reads it back off the same card). A
/// card exiled face down (hideaway, foretell) has no characteristics and so no abilities while it is (CR 406.3a, 708.2):
/// it gives itself none (`cards.current` reads only a face-down permanent's face-down values). A copy of a card is cast only as the prepare spell it is, never by a permission of the card it copies.
/// `player` is who would cast it: "you" on the card is its controller (CR 109.5), so no other player is offered it.
pub(crate) fn own_zone_casts(cards: &CardTable, s: &GameState, log: &[Record], card: ObjectId, player: PlayerId) -> Vec<Given<ExileCast>> {
    let obj = s.obj(card);
    let zone = obj.zone.kind();
    if obj.card_copy || obj.face_down_card() || !matches!(zone, ZoneKind::Exile | ZoneKind::Graveyard) || obj.controller != player {
        return Vec::new();
    }
    let printed = cards.current(obj);
    let items = cards.get(printed).exile_casts;
    if !items.iter().any(|c| c.from == zone) || crate::layers::lost_all_abilities(cards, s, log, card) {
        return Vec::new();
    }
    items
        .iter()
        .enumerate()
        .filter(|(_, what)| what.from == zone)
        .map(|(k, what)| Given { source: card, controller: obj.controller, grant: Grant::new(card, AbilityRef::exile_cast(printed, k)), acquired: s.copy_acquired(card, cards.linked_card(printed)), what, by: None, words: None, whose: None })
        .collect()
}

/// The alternative costs the permanents on the battlefield give the spells players cast (CR 118.9, 601.2b), and those a
/// resolved spell or ability gave the next spell of a player for a duration (`EffectKind::SpellAlternative`, CR 611.2c): the
/// latter belong to the player, whatever has become of their source.
pub(crate) fn spell_alternatives_of(cards: &CardTable, s: &GameState, log: &[Record]) -> Vec<Given<SpellAlternative>> {
    let mut all = given(cards, s, log, RuleList::SpellAlternatives, |d| d.spell_alternatives, AbilityRef::spell_alternative);
    for e in &s.effects {
        if let EffectKind::SpellAlternative { card, index, words, .. } = e.kind {
            let ability = AbilityRef::lasting_spell_alternative(card, index as usize);
            let what = &cards.get(card).lasting_spell_alternatives[index as usize];
            let words = Some(words);
            all.push(Given { source: e.source, controller: e.controller, grant: Grant::new(e.source, ability), acquired: Acquired::OWN, what, by: None, words, whose: None });
        }
    }
    all
}

/// The listed static ability a `Grant` names, read from its card: what an action made by it is made by, whatever else the
/// battlefield holds. The action was offered as it stands, so it is there.
fn named<T>(q: &dyn Query, cards: &CardTable, g: Grant, list: fn(&'static CardDef) -> &'static [T], k: Option<usize>) -> Option<Given<T>> {
    let what = list(cards.get(g.ability.card)).get(k?)?;
    let s = q.state();
    Some(Given { source: g.object, controller: s.obj(g.object).controller, grant: g, acquired: grant_acquired(q, cards, g), what, by: cards.link_of_text(s, g.object, g.ability.card), words: None, whose: None })
}

/// Whether `what`, given by a text in the words `a` and by one in the words `b`, does the same to a spell cast or a land played by
/// it (`GrantedWay::spell_effects`, `gains`), so that which of the two is used is nothing to choose: Chainer, Nightmare Adept's
/// permission names no word a text change could have changed. What it lets be cast is not asked: `Given::reads` lets what either does.
fn ways_alike(what: &GrantedWay, a: Words, b: Words) -> bool {
    a == b || what.gains.is_none() && what.spell_effects.iter().all(|kind| kind.worded(a) == kind.worded(b))
}

/// The effects of resolved spells or abilities that gave `player` the way `g` names, `what` (`EffectKind::LastingWay`), oldest first:
/// the place of each among the state's effects, and the words of the text that made it (CR 612.1, 611.2c). Of those of one ability,
/// the ones that do the same (`ways_alike`), to the cards of the same graveyard where they name one, as the `Grant::nth` told
/// apart. None where `g` names no such way.
fn lasting_way_effects(s: &GameState, what: &GrantedWay, g: Grant, player: PlayerId) -> Vec<(usize, Words)> {
    let k = g.ability.as_lasting_way();
    let mut apart: Vec<(Option<PlayerId>, Words)> = Vec::new();
    let mut named = Vec::new();
    for (at, e) in s.effects.iter().enumerate() {
        let EffectKind::LastingWay { card, index, player: p, words, whose, .. } = e.kind else { continue };
        if e.source != g.object || card != g.ability.card || Some(usize::from(index)) != k || p != player {
            continue;
        }
        let nth = apart.iter().position(|&(of, other)| of == whose && ways_alike(what, other, words)).unwrap_or_else(|| {
            apart.push((whose, words));
            apart.len() - 1
        });
        if nth == g.nth as usize {
            named.push((at, words));
        }
    }
    named
}

/// The text of the way `g` names, where a resolved spell or ability gave it to `player`, with its card and the words it is read in
/// (CR 612.1): of several effects offered as one, those of the first that lets `card` be cast or played.
pub(crate) fn lasting_way_text(q: &dyn Query, cards: &CardTable, g: Grant, player: PlayerId, card: ObjectId) -> Option<(&'static str, CardId, Words)> {
    g.ability.as_lasting_way()?;
    let way = named_way(q, cards, g, player)?;
    let effects = lasting_way_effects(q.state(), way.what, g, player);
    let lets = |words| usable_cost(way.what, &WithWords { q, source: way.source, words, into: Target::None, value: 0, player: None }, &way.asker(), card, player).is_some();
    let words = effects.iter().map(|&(_, words)| words).find(|&words| lets(words)).or(way.words)?;
    Some((way.what.text, g.ability.card, words))
}

/// The way `g` names that `player` casts by. One a resolved spell or ability gave is the effect's that gave it to `player`
/// (CR 611.2a): one source can have given the way to two players (The Tomb of Aclazotz activated by each of two controllers).
pub(crate) fn named_way(q: &dyn Query, cards: &CardTable, g: Grant, player: PlayerId) -> Option<Given<GrantedWay>> {
    let s = q.state();
    if let Some(k) = g.ability.as_lasting_way() {
        let what = cards.get(g.ability.card).lasting_ways.get(k)?;
        let &(at, words) = lasting_way_effects(s, what, g, player).first()?;
        let EffectKind::LastingWay { whose, .. } = s.effects[at].kind else { return None };
        return Some(Given { source: g.object, controller: player, grant: g, acquired: Acquired::OWN, what, by: None, words: Some(words), whose });
    }
    // One the permanent was given (`AbilityDef::GrantedWay`): of the card that lists it, linked to nothing of a component's.
    if g.ability.is_delayed() {
        let what = cards.get(g.ability.card).permanent_way(g.ability)?;
        return Some(Given { source: g.object, controller: s.obj(g.object).controller, grant: g, acquired: grant_acquired(q, cards, g), what, by: None, words: None, whose: None });
    }
    named(q, cards, g, |d| d.granted_ways, g.ability.as_granted_way())
}

/// The layer effects the top-of-library rule `g` names puts on a spell cast by it until end of turn
/// (`PlayRule::LibraryTopSpellsGaining`): none for any other rule or way.
fn library_top_gains(cards: &CardTable, g: Grant) -> &'static [EffectKind] {
    match play_rule_at(cards, g.ability) {
        Some(PlayRule::LibraryTopSpellsGaining(_, kinds)) => kinds,
        _ => &[],
    }
}

/// Whether the way `g` names that `player` casts by puts layer effects on the spell (`GrantedWay::spell_effects`, `gains`,
/// `PlayRule::LibraryTopSpellsGaining`).
pub(crate) fn way_changes_spell(q: &dyn Query, cards: &CardTable, g: Grant, player: PlayerId) -> bool {
    !library_top_gains(cards, g).is_empty() || named_way(q, cards, g, player).is_some_and(|w| !w.what.spell_effects.is_empty() || w.what.gains.is_some())
}

/// Whether the way `g` names that `player` casts a card by is an ability the card was given (CR 400.7g): a way a permanent or
/// an effect gives as one (`GrantedWay::gives_ability`), and a retrace the card does not print (Wrenn and Six).
fn way_given_to_card(q: &dyn Query, cards: &CardTable, g: Grant, player: PlayerId) -> bool {
    if g.ability.is_retrace() {
        return !cards.get(g.ability.card).printed_keywords().has(Keyword::Retrace);
    }
    named_way(q, cards, g, player).is_some_and(|w| w.what.gives_ability())
}

/// The way `by` names that `player` casts by, where the spell has something of it: what it makes the spell
/// (`way_changes_spell`) or the ability it is (`way_given_to_card`). `by` itself, as `SpellsAsCast` tells the spells it judges
/// apart. `None` for any other way and for a cast by none.
pub(crate) fn way_of_spell(q: &dyn Query, cards: &CardTable, by: Option<Grant>, player: PlayerId) -> Option<Grant> {
    by.filter(|&g| way_changes_spell(q, cards, g, player) || way_given_to_card(q, cards, g, player))
}

/// The ability given to `card` that `player` casts it by (CR 400.7g): the way `by` names (`way_given_to_card`), or the one
/// whose own instruction has the card cast as it resolves - the miracle a permanent gave it (CR 702.94a: Molecule Man) or the
/// suspend an effect did (CR 702.62a: Taigam, Master Opportunist). An ability the card prints is in the spell's text.
fn given_way_cast_by(cx: &Cx, by: Option<Grant>, player: PlayerId, card: ObjectId) -> Option<AbilityRef> {
    if let Some(g) = by {
        return way_given_to_card(cx, cx.cards(), g, player).then_some(g.ability);
    }
    let item = cx.instructing().filter(|i| i.kind == StackKind::Triggered && i.object == card)?;
    let suspend = AbilityRef { card: cx.cards().intrinsic, index: cantrip_api::intrinsic::SUSPEND_CAST };
    let given = if item.ability.is_miracle() {
        Miracle::of_data(cx, card, item.data).is_some_and(|m| m.granter.is_some())
    } else {
        item.ability == suspend && cx.card(cx.s().obj(card).card).suspend.is_none()
    };
    given.then_some(item.ability)
}

/// "If you cast a spell this way, it is a [subtype] in addition to its other types" (`GrantedWay::spell_effects`, CR 613.1d,
/// 611.2a) and "if you do, it gains [ability]" (`GrantedWay::gains`, CR 611.3d): puts the layer effects the way `by` names
/// gives the spell on `spell`, cast by `player` - a permanent spell's carried to the permanent it becomes (CR 400.7a-b),
/// whether or not the permanent that gave the way is still there. One effect, of one timestamp (`way_timestamp`). Put on it
/// as it is cast (`cast`), and on the spell it would be as it is judged before (`ops::as_cast`), so the offer, the cost
/// changes it reads (CR 601.2f: Herald's Horn) and the spell cast agree. Whether there were any.
///
/// And the ability itself by which it is cast, where its card (`card`, which became `spell`) was given one (CR 400.7g,
/// `given_way_cast_by`, `EffectKind::GivenWay`).
///
/// Each names the words of the text that gives the way (CR 612.1, 612.2, `EffectKind::worded`): a way a resolved ability
/// gave, that ability's as it resolved (`Given::words`: a text change on the Tomb of Aclazotz before it is activated
/// changes the Vampire it names, one after changes nothing the ability did, CR 113.7a, 611.2c); a static ability's, its
/// source's as the spell is cast. Made as it is cast, the effect then names the type it names for good. An ability it gives
/// keeps those words with it (`ContinuousEffect::words`).
///
/// And "if you cast a [creature] spell this way, it gains [ability] until end of turn" of the top-of-library rule it is cast
/// by (`PlayRule::LibraryTopSpellsGaining`, CR 611.2a).
pub(crate) fn give_way_spell_effects(cx: &mut Cx, by: Option<Grant>, player: PlayerId, card: ObjectId, spell: ObjectId) -> bool {
    let given = given_way_cast_by(cx, by, player, card);
    if let Some(ability) = given {
        let (source, timestamp) = (by.map_or(card, |g| g.object), cx.st().timestamp());
        let kind = EffectKind::GivenWay(ability);
        cx.st().effect_push(ContinuousEffect { source, controller: player, timestamp, affected: spell, kind, duration: Duration::Indefinite, words: Words::NONE });
    }
    let Some(g) = by else { return given.is_some() };
    let gained = library_top_gains(cx.cards(), g);
    if !gained.is_empty() {
        let (words, timestamp) = (cantrip_api::words(cx.cards(), cx.s(), g.object), cx.st().timestamp());
        for &kind in gained {
            let kind = kind.worded(words);
            cx.st().effect_push(ContinuousEffect { source: g.object, controller: player, timestamp, affected: spell, kind, duration: Duration::EndOfTurn, words: Words::NONE });
        }
        return true;
    }
    let Some(way) = named_way(cx, cx.cards(), g, player) else { return given.is_some() };
    if way.what.spell_effects.is_empty() && way.what.gains.is_none() {
        return given.is_some();
    }
    let words = way_words(cx, &way);
    let timestamp = way_timestamp(cx, &way);
    for &kind in way.what.spell_effects {
        let kind = kind.worded(words);
        cx.st().effect_push(ContinuousEffect { source: g.object, controller: player, timestamp, affected: spell, kind, duration: Duration::Indefinite, words: Words::NONE });
    }
    if let Some(n) = way.what.gains {
        give_ability(cx, g.object, player, spell, AbilityRef::delayed(g.ability.card, n), timestamp, words);
    }
    true
}

/// The words of the text that gives `way`: a resolved ability's as it resolved, a static ability's source's now.
pub(crate) fn way_words(cx: &Cx, way: &Given<GrantedWay>) -> Words {
    way.words.unwrap_or_else(|| cantrip_api::words(cx.cards(), cx.s(), way.source))
}

/// The timestamp of what `way` does to a spell cast or a land played by it. A static ability's is a continuous effect from
/// that ability (CR 611.3d), so it has that ability's timestamp (CR 613.7a, `rule_timestamp`), and a new one with it
/// (`GameState::give_new_timestamp`) - Titania's Song newer than Serra Paragon takes the ability from a Mox cast by it.
/// A resolved ability's begins as the spell is put on the stack (CR 611.2f, 601.2a).
pub(crate) fn way_timestamp(cx: &mut Cx, way: &Given<GrantedWay>) -> u32 {
    if way.words.is_some() {
        return cx.st().timestamp();
    }
    rule_timestamp(cx.cards(), cx.s(), &cx.g.log, way.source, way.grant.ability)
}

/// "[Such] spells you cast gain [ability] as you cast them" (`CardDef::spell_gains`, CR 610.5, 601.2a): `spell`, put on the
/// stack by `player` as the face it is cast as, gains each such ability a permanent gives it now - before its modes, costs
/// and targets are announced, and whatever it is then cast for. It keeps them, and so does the permanent it becomes (CR
/// 400.7a-b, `ops::carry_effects`), whether or not what gave them is still there. Given as it is cast (`cast`), and to the
/// spell it would be as it is judged before (`ops::as_cast`). One-shot effects (CR 610.5), so they are as old as the cast, not
/// as what made them. Whether there were any.
///
/// So does each effect of a resolved spell or ability that gives spells of `player`'s an ability (`EffectKind::SpellGain`), which
/// begins to apply as the spell is put on the stack (CR 611.2f) and so is as old as that too. "The next [such] spell" is this one:
/// the effect is used up here, and is there again if the cast is taken back (CR 734.1), which takes the whole state back. Two
/// such effects both apply to it.
pub(crate) fn give_spell_gains(cx: &mut Cx, player: PlayerId, spell: ObjectId) -> bool {
    let gained: Vec<(ObjectId, PlayerId, AbilityRef)> = static_rules::spell_gainers(cx)
        .flat_map(|t| {
            let cx = &*cx;
            let (source, controller, def) = (t.id, t.controller, t.def);
            def.spell_gains
                .iter()
                .enumerate()
                .filter(move |&(k, gain)| (gain.gains)(cx, &t.plain_asker(cx, RuleList::SpellGains, k), spell, player))
                .map(move |(_, gain)| (source, controller, AbilityRef::delayed(cx.card_id(def), gain.ability)))
        })
        .collect();
    for &(source, controller, ability) in &gained {
        let words = cantrip_api::words(cx.cards(), cx.s(), source);
        let timestamp = cx.st().timestamp();
        give_ability(cx, source, controller, spell, ability, timestamp, words);
    }
    let lasting: Vec<(ContinuousEffect, LastingSpellGain, AbilityRef, Words)> =
        cx.s().effects.iter().filter_map(|e| lasting_spell_gain(cx, cx, e, player, spell).map(|(gain, ability, words)| (*e, gain, ability, words))).collect();
    for &(e, _, ability, words) in &lasting {
        let timestamp = cx.st().timestamp();
        give_ability(cx, e.source, e.controller, spell, ability, timestamp, words);
    }
    if lasting.iter().any(|(_, gain, ..)| gain.next) {
        cx.st().effects_retain(|e| !lasting.iter().any(|(used, gain, ..)| gain.next && used == e));
    }
    !gained.is_empty() || !lasting.is_empty()
}

/// What the lasting effect `e` gives `spell`, being cast by `player`, if it gives it anything (`EffectKind::SpellGain`): the
/// ability, and the words it has, those of the text that made the effect as it resolved (CR 608.2h). `q` reads the spell: a card
/// judged before it is cast, as the face it would be cast as (`AsFace`).
fn lasting_spell_gain(cx: &Cx, q: &dyn Query, e: &ContinuousEffect, player: PlayerId, spell: ObjectId) -> Option<(LastingSpellGain, AbilityRef, Words)> {
    let EffectKind::SpellGain { card, index, player: whose, words } = e.kind else { return None };
    let gain = cx.card(card).lasting_spell_gains[index as usize];
    let ability = AbilityRef::delayed(card, gain.gain.ability);
    let asker = Asker::ability(e.source, e.controller, AbilityInstance::new(ability, Acquired::OWN), None);
    let reads = WithWords { q, source: e.source, words, into: Target::None, value: 0, player: None };
    (whose == player && (gain.gain.gains)(&reads, &asker, spell, player)).then_some((gain, ability, words))
}

/// The abilities the lasting effects of resolved spells and abilities would give `card`, not cast yet, as `player` puts it on the
/// stack (`EffectKind::SpellGain`, CR 611.2f, 601.2a), read by `q`: what may be judged of the cast before it (`payable::pay_with`).
pub(crate) fn will_be_given(cx: &Cx, q: &dyn Query, player: PlayerId, card: ObjectId) -> Vec<AbilityRef> {
    cx.s().effects.iter().filter_map(|e| lasting_spell_gain(cx, q, e, player, card).map(|(_, ability, _)| ability)).collect()
}

/// `affected`, a spell being cast or a land played, gains `ability` from `source`, controlled by `controller`, whose text has
/// `words`: with no duration stated, it lasts for the rest of the game (CR 611.3d), on a spell and the permanent it becomes.
pub(crate) fn give_ability(cx: &mut Cx, source: ObjectId, controller: PlayerId, affected: ObjectId, ability: AbilityRef, timestamp: u32, words: Words) {
    let kind = EffectKind::AddAbility(ability);
    cx.st().effect_push(ContinuousEffect { source, controller, timestamp, affected, kind, duration: Duration::Indefinite, words });
    // A static ability given to it that affects other objects makes it, as a permanent, a source of static abilities.
    if matches!(cx.cards().ability(ability), AbilityDef::Static(s) if !s.own) {
        cx.st().see_statics();
    }
}

pub(crate) fn named_exile_cast(q: &dyn Query, cards: &CardTable, g: Grant) -> Option<Given<ExileCast>> {
    named(q, cards, g, |d| d.exile_casts, g.ability.as_exile_cast())
}

pub(crate) fn named_alternative(q: &dyn Query, cards: &CardTable, g: Grant) -> Option<Given<SpellAlternative>> {
    // One a resolved spell or ability gave a player's next spell is its effect's, whose controller is "you" (CR 611.2c).
    if let Some(k) = g.ability.as_lasting_spell_alternative() {
        let what = cards.get(g.ability.card).lasting_spell_alternatives.get(k)?;
        let (e, words) = q.state().effects.iter().find_map(|e| match e.kind {
            EffectKind::SpellAlternative { card, index, words, .. } if e.source == g.object && card == g.ability.card && usize::from(index) == k => Some((e, words)),
            _ => None,
        })?;
        return Some(Given { source: g.object, controller: e.controller, grant: g, acquired: Acquired::OWN, what, by: None, words: Some(words), whose: None });
    }
    named(q, cards, g, |d| d.spell_alternatives, g.ability.as_spell_alternative())
}

/// The permissions that let `card`, a card in exile, be cast as itself right now (CR 601.3): a permanent's, and the card's
/// own (CR 113.6e); each with the player it lets cast it and what it is called, for the card's face to say.
pub fn exile_cast_texts(game: &crate::Game, card: ObjectId) -> Vec<(PlayerId, &'static str)> {
    let (q, cards, log): (&dyn Query, &CardTable, &[Record]) = (game, game.cards, &game.log);
    let s = q.state();
    if !s.obj(card).zone.is(ZoneKind::Exile) {
        return Vec::new();
    }
    let _face_up = layers::judged_face_up(s, card);
    // The permanents' permissions, and the card's own (CR 113.6e), with its controller as "you".
    exile_casts_of(cards, s, log)
        .into_iter()
        .chain(own_zone_casts(cards, s, log, card, s.obj(card).controller))
        .filter(|c| c.allows(q, card, c.controller))
        .map(|c| (c.controller, c.what.text))
        .collect()
}

/// Whether a card, or the face of it that would be cast, may be cast whenever its caster could cast an instant (CR 307.5,
/// 702.8): an instant, a spell with flash, or one a permission lets them cast as though it had flash - an effect's for some
/// card types, a static ability's (Sigarda's Aid, Valley Floodcaller, Rattlechains) - judged on the spell it would be on
/// the stack (`as_though_flash`): the face alone (CR 709.3a, 712.6a, 716.3a, 721.3a, 702.103b), so "noncreature spells" finds
/// a creature's sorcery Adventure and a bestowed Aura is an Aura spell, under its caster.
pub(crate) struct Speed<'a> {
    pub(crate) cx: &'a Cx<'a>,
    pub(crate) card: ObjectId,
    /// The player who would cast the card, whom a conditional permission of its own is judged for.
    pub(crate) player: PlayerId,
}

impl Speed<'_> {
    /// The card cast as itself, with the card's own "you may cast this spell as though it had flash".
    pub(crate) fn whole(&self, def: &'static CardDef) -> bool {
        flash_of_its_own(self.cx, def, self.card, self.player) || flash_for_x(self.cx, def, self.card).is_some() || as_though_flash(self.cx, self.card, None)
    }

    /// The card cast as `face`: a split card's half or a Room's door, an Adventure or an Omen, a back face, a bestowed Aura.
    pub(crate) fn face(&self, face: &'static CardDef) -> bool {
        face.is(CardType::Instant) || has_flash(self.cx, face, self.card, Some(face)) || as_though_flash(self.cx, self.card, Some(self.cx.card_id(face)))
    }

    /// The card cast as the face a way number names.
    pub(crate) fn of(&self, whole: &'static CardDef, way: u8, face: &'static CardDef) -> bool {
        if way == 0 { self.whole(whole) } else { self.face(face) }
    }

    /// `of`, or `None` where a permission is not yet judged on the spell the card would be (`as_though_flash_judged`): asked
    /// for (`ask`) only where it would change what is offered.
    pub(crate) fn of_judged(&self, whole: &'static CardDef, way: u8, face: &'static CardDef) -> Option<bool> {
        let (cx, card) = (self.cx, self.card);
        let of_its_own = if way == 0 {
            flash_of_its_own(cx, whole, card, self.player) || flash_for_x(cx, whole, card).is_some() || pays_for_flash(cx, whole, card)
        } else {
            face.is(CardType::Instant) || has_flash(cx, face, card, Some(face))
        };
        if of_its_own {
            return Some(true);
        }
        as_though_flash_judged(self.cx, self.card, self.face_id(way, face))
    }

    /// Asks for `of_judged` to be judged.
    pub(crate) fn ask(&self, way: u8, face: &'static CardDef) {
        ask_as_though_flash(self.cx, self.card, self.face_id(way, face));
    }

    /// The face a way number names, as `as_though_flash` names it: `None` for the card itself.
    fn face_id(&self, way: u8, face: &'static CardDef) -> Option<CardId> {
        (way != 0).then(|| self.cx.card_id(face))
    }
}

/// "You may cast this spell as though it had flash if [condition]" (CR 307.5, 702.8): the card's own conditional permission
/// (`CardDef::flash_if`), judged for `player`, who would cast it, now - as the casting would start (the rulings: losing what the
/// condition asks for during the casting, or in response to the spell, changes nothing).
pub(crate) fn flash_if_met(cx: &Cx, def: &CardDef, card: ObjectId, player: PlayerId) -> bool {
    def.flash_if.is_some_and(|condition| condition(cx, &Asker::spell(card, player))) && has_its_abilities(cx, card)
}

/// Whether `card`, cast or played as `face` (`None`: itself), has flash (CR 702.8a, which functions where the card is played from):
/// what the face prints, and, while a static ability reaches cards outside the battlefield (`layers::statics_everywhere`), what the
/// layers make of that face where the card is (CR 601.3e, 613.1f) - given by Teferi, Mage of Zhalfir, or lost to Yixlid Jailer.
/// Whether the spell will have it on the stack is not asked: a player must be allowed to cast it to begin (CR 601.2, 601.3).
pub(crate) fn has_flash(cx: &Cx, printed: &CardDef, card: ObjectId, face: Option<&'static CardDef>) -> bool {
    let outside = {
        let t = cx.g.spells_as_cast.borrow();
        if t.open { t.outside } else { layers::statics_everywhere(cx.cards(), cx.s()) }
    };
    if !outside {
        return printed.keywords.has(Keyword::Flash);
    }
    match face {
        Some(face) => layers::chars_as_face(cx.cards(), cx.s(), &cx.g.log, card, cx.card_id(face)),
        None => cx.chars(card),
    }
    .has(Keyword::Flash)
}

/// Whether the abilities `card` prints about when it may be cast are there where it is (CR 113.6e, 601.3): a card in a graveyard
/// under Yixlid Jailer has none.
pub(crate) fn has_its_abilities(cx: &Cx, card: ObjectId) -> bool {
    !layers::lost_all_abilities(cx.cards(), cx.s(), &cx.g.log, card)
}

/// "You may cast this spell as though it had flash if X is 3 or less" (`CardDef::flash_if_x_at_most`): that X, while the card has
/// the ability.
fn flash_for_x(cx: &Cx, def: &CardDef, card: ObjectId) -> Option<u32> {
    def.flash_if_x_at_most.filter(|_| has_its_abilities(cx, card))
}

/// "You may cast this spell as though it had flash if you pay {2} more to cast it" (CR 307.5, 601.2b, 118.8): the card's own
/// permission, bought with its optional cost (`OptionalCost::flash`). It is offered whenever an instant could be cast; the
/// cost is owed only if the cast could not be made without it (`flash_cost_needed`).
pub(crate) fn pays_for_flash(cx: &Cx, def: &CardDef, card: ObjectId) -> bool {
    def.optional_cost.is_some_and(|o| o.flash) && has_its_abilities(cx, card)
}

/// Whether `player` casting `card` (its card `whole`, by its own way 0) now needs the card's own "you may cast this spell as
/// though it had flash if you pay {2} more" (CR 601.2b, 118.8): no sorcery could be cast now (CR 307.1) and nothing of the
/// card's own lets it be cast now (`flash_of_its_own`). Its cost is owed where, besides, no permission another object gives
/// and no alternative cost that says so (Primal Prayers) lets the cast be made, which the offer judges on the spell the card
/// would be and the cast on the spell it is. Read before the spell goes on the stack. Where it is not owed, the cost may still
/// be paid or not, as any optional cost is announced (Oakshade Stalker's 2021-11-19 ruling: "even if it's night").
pub(crate) fn flash_cost_needed(cx: &Cx, whole: &CardDef, card: ObjectId, player: PlayerId) -> bool {
    pays_for_flash(cx, whole, card) && !sorcery_timing(cx, player) && !flash_of_its_own(cx, whole, card, player)
}

/// The greatest X `player` may announce for `card` (its card `whole`, cast as itself) where the card's own "you may cast this
/// spell as though it had flash if X is 3 or less" (`CardDef::flash_if_x_at_most`, CR 601.3b) is needed to cast it now: no sorcery
/// could be cast now (CR 307.1) and nothing else of the card's own lets it be cast now. `None` where X is free: the permission
/// says nothing of X, only when the spell may be cast. It is needed where, besides, no permission another object gives lets the
/// cast be made (`other_flash_permissions`). Read before the spell goes on the stack.
pub(crate) fn flash_most_x(cx: &Cx, whole: &CardDef, card: ObjectId, player: PlayerId) -> Option<u32> {
    flash_for_x(cx, whole, card).filter(|_| !sorcery_timing(cx, player) && !flash_of_its_own(cx, whole, card, player))
}

/// The card's own permission to be cast whenever an instant could be, whatever is announced: it is an instant or has flash, or
/// prints "you may cast this spell as though it had flash" (`cast_as_though_flash`) or a condition for it that holds (`flash_if`).
fn flash_of_its_own(cx: &Cx, def: &CardDef, card: ObjectId, player: PlayerId) -> bool {
    def.is(CardType::Instant)
        || has_flash(cx, def, card, None)
        || (def.cast_as_though_flash && has_its_abilities(cx, card))
        || flash_if_met(cx, def, card, player)
}

/// What `alternatives_for` is asked of an alternative cost given to a spell.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asks {
    /// Whether the spell has the ability (`SpellAlternative::applies`).
    Ability,
    /// Whether the spell may be cast for the cost now: it has the ability, and `SpellAlternative::condition` holds.
    Cost,
}

/// The alternative costs among `all` (`spell_alternatives_of`) that `player` may pay rather than the mana cost of `card` cast
/// as `face` (CR 118.9, 601.2b), `whole` when that is the card itself: judged on that face (CR 709.3a, 716.3a, 712.6a), in
/// the zone the card is in, the spell's characteristics those it would have on the stack under `player` where they are not
/// the card's there (`spell`, `SpellsAsCast`: Dracogenesis's "Dragon spells" finds an opponent's creature card the caster's
/// Arcane Adaptation makes a Dragon as their spell). One that two permanents of a player give (two copies of a card) is offered once,
/// by the first, since paying it is one choice - but for one of which it matters whose is used (`SpellAlternative::each_giver_apart`):
/// each permanent's is an instance of its own (CR 113.2c), however alike they are now, and which is used is a choice.
/// `asks`: those the spell has, or only those that may be paid now.
#[allow(clippy::too_many_arguments)]
pub(crate) fn alternatives_for(
    q: &dyn Query,
    cards: &CardTable,
    all: &[Given<SpellAlternative>],
    player: PlayerId,
    card: ObjectId,
    face: &'static CardDef,
    whole: bool,
    spell: Option<Chars>,
    asks: Asks,
) -> Vec<Given<SpellAlternative>> {
    if all.is_empty() {
        return Vec::new();
    }
    let _others = q.others_text();
    let view = (!whole).then(|| QueryAsFace { q, cards, spell: card, face: cards.id_of(face) });
    let at_face: &dyn Query = match &view {
        Some(view) => view,
        None => q,
    };
    let as_spell = spell.map(|chars| AsSpell { q: at_face, spell: card, chars });
    let judged: &dyn Query = match &as_spell {
        Some(view) => view,
        None => at_face,
    };
    let mut applying: Vec<Given<SpellAlternative>> = Vec::new();
    for given in all {
        let alike = |a: &Given<SpellAlternative>| a.controller == given.controller && std::ptr::eq(a.what, given.what);
        if applying.iter().any(|a| alike(a) && (a.source == given.source || !given.what.each_giver_apart())) {
            continue;
        }
        // One a resolved spell or ability made reads its source's text through the words it was made with (CR 612.1, 608.2h).
        let with_words = given.words.map(|words| WithWords { q: judged, source: given.source, words, into: Target::None, value: 0, player: None });
        let reads: &dyn Query = match &with_words {
            Some(view) => view,
            None => judged,
        };
        let applies = |q: &dyn Query, asker: &Asker, card: ObjectId| {
            (given.what.applies)(q, asker, card, player)
                && (asks == Asks::Ability || given.what.condition.is_none_or(|holds| holds(q, asker, card, player)))
        };
        // An X still to be announced for a cost that is the mana cost may be what gives the spell the quality (CR 601.4).
        let x_to_come = matches!(given.what.cost, InsteadOfManaCost::ItsManaCost(_)) && !q.obj(card).zone.is(ZoneKind::Stack);
        if if x_to_come { allowed_with_some_x(reads, &given.asker(), applies, card) } else { applies(reads, &given.asker(), card) } {
            applying.push(*given);
        }
    }
    applying
}

/// Whether the static ability that gave `spell`, on the stack, the alternative cost it was cast for (`by`, and which `instance`
/// of it, as `Event::PaidAlternative` records them) gives it to the spell now, and what it says (CR 611.3a, 702.152b): it
/// is still there, and the spell still has the quality it asks for (`SpellAlternative::applies`), its X announced (CR 202.3e).
pub(crate) fn still_gives_alternative(cx: &Cx, by: Grant, instance: AbilityAcquisition, player: PlayerId, spell: ObjectId) -> Option<Given<SpellAlternative>> {
    let _others = cx.others_text();
    let given = spell_alternatives_of(cx.cards(), cx.s(), &cx.g.log)
        .into_iter()
        .find(|a| a.grant == by && AbilityInstance::new(by.ability, a.acquired).acquisition == instance)?;
    let with_words = given.words.map(|words| WithWords { q: cx, source: given.source, words, into: Target::None, value: 0, player: None });
    let reads: &dyn Query = match &with_words {
        Some(view) => view,
        None => cx,
    };
    (given.what.applies)(reads, &given.asker(), spell, player).then_some(given)
}

/// "If you do, it gains [ability]": `spell`, put on the stack to be cast by `player` for the alternative cost `by` gives, gains what
/// that says (`SpellAlternative::gains`, CR 611.3d), as a spell cast by a way does (`give_way_spell_effects`), with the timestamp
/// of the static ability that gives it (`rule_timestamp`). Whether it gained any.
pub(crate) fn give_alternative_gains(cx: &mut Cx, by: Grant, player: PlayerId, spell: ObjectId) -> bool {
    let Some(given) = named_alternative(cx, cx.cards(), by) else { return false };
    let Some(n) = given.what.gains else { return false };
    let words = given.words.unwrap_or_else(|| cantrip_api::words(cx.cards(), cx.s(), given.source));
    let timestamp = if given.words.is_some() { cx.st().timestamp() } else { rule_timestamp(cx.cards(), cx.s(), &cx.g.log, given.source, by.ability) };
    give_ability(cx, by.object, player, spell, AbilityRef::delayed(by.ability.card, n), timestamp, words);
    true
}

/// Which faces a permission lets be cast (CR 601.3e): each is judged as the spell it would be (CR 709.3a, 716.3a, 712.6a).
#[derive(Clone, Copy)]
pub(crate) enum Allows {
    /// Every face.
    Any,
    /// The spells a play permission names (`PlayGrant::spells`): "you may cast red spells from among them".
    Spells(SpellsAllowed),
    /// One spell of each nonland card type from among the cards this grant names (`SpellsAllowed::OneOfEachCardType`).
    OnePerCardType(Grant),
    /// A permanent's permission to cast cards in exile (Dawnhand Dissident's "creature spells").
    Exile(Asker, &'static ExileCast),
    /// A permanent's rule for the top of the library (Mystic Forge's "artifact spells and colorless spells").
    Top(Asker, fn(&dyn Query, &Asker, ObjectId) -> bool),
    /// A way a permanent gives that is a permission for the face's mana cost (Lurrus's "a permanent spell with mana value 2
    /// or less"): the way as it was given, whose words its cost is read in (`Given::reads`), and what it says.
    Way(Given<GrantedWay>, &'static GrantedWay),
}

impl Allows {
    pub(crate) fn face(&self, q: &dyn Query, card: ObjectId, player: PlayerId) -> bool {
        let _others = q.others_text();
        match *self {
            Allows::Any | Allows::Spells(SpellsAllowed::Any) => true,
            Allows::Spells(SpellsAllowed::OfColor(color)) => q.chars(card).colors.has(color),
            Allows::Spells(SpellsAllowed::InstantOrSorcery) => q.chars(card).is(CardType::Instant) || q.chars(card).is(CardType::Sorcery),
            Allows::Spells(SpellsAllowed::Permanent) => !q.chars(card).is(CardType::Instant) && !q.chars(card).is(CardType::Sorcery),
            Allows::Spells(SpellsAllowed::Creature) => q.chars(card).is(CardType::Creature),
            Allows::Spells(SpellsAllowed::Noncreature) => !q.chars(card).is(CardType::Creature),
            Allows::Spells(SpellsAllowed::Artifact) => q.chars(card).is(CardType::Artifact),
            Allows::Spells(SpellsAllowed::Equipment) => q.chars(card).has_subtype(Subtype::Equipment),
            // Named by no grant, it is of no group of cards (`Route::permission`).
            Allows::Spells(SpellsAllowed::OneOfEachCardType | SpellsAllowed::None) => false,
            Allows::OnePerCardType(by) => {
                let mut spells: Vec<TypeSet> = q.history().casts_by(player).filter(|c| c.by == by).map(|c| c.types).collect();
                spells.push(q.chars(card).types);
                each_has_a_card_type_of_its_own(&spells, TypeSet::of(&[CardType::Land]))
            }
            Allows::Exile(asker, c) => (c.allows)(q, &asker, card, player),
            Allows::Top(asker, f) => allowed_with_some_x(q, &asker, f, card),
            Allows::Way(way, _) => way.usable_cost(q, card, player).is_some(),
        }
    }
}

/// Whether `spells` can each be given a card type it has that no other is given and `taken` hasn't: "for each nonland card type,
/// you may cast a spell of that type" of all of them.
fn each_has_a_card_type_of_its_own(spells: &[TypeSet], taken: TypeSet) -> bool {
    let Some((first, rest)) = spells.split_first() else { return true };
    first.iter().any(|t| !taken.has(t) && each_has_a_card_type_of_its_own(rest, taken.with(t)))
}

/// The most mana value a spell's X is tried up to before it is cast (`allowed_with_some_x`, `deltas_by_x`): no permission and no
/// cost change printed asks for a spell of a mana value past it.
pub(crate) const MOST_MANA_VALUE_TRIED: u32 = 64;

/// Whether a permission for spells of some quality (`f`) lets `card` be begun to be cast (CR 601.3): where the X the spell
/// will be announced with could give it the quality, it may be - Glarb, Calamity's Augur's "spells with mana value 4 or
/// greater" lets an {X} spell be cast with an X that makes its mana value 4 or greater (its ruling), as a choice made in the
/// proposal lifts a ban (CR 601.3a). The spell with its X announced is judged again once its proposal is complete, and the
/// cast taken back if the X chosen does not give it the quality (CR 601.6, `cast`). X is read through the spell's mana value
/// alone (CR 202.3e), so a permission that never asks it is judged once, with X as 0 off the stack (CR 107.3).
fn allowed_with_some_x(q: &dyn Query, asker: &Asker, f: impl Fn(&dyn Query, &Asker, ObjectId) -> bool, card: ObjectId) -> bool {
    let as_zero = WithX { q, spell: card, more: 0, read: std::cell::Cell::new(false) };
    if f(&as_zero, asker, card) {
        return true;
    }
    let per = u32::from(q.mana_cost(card).x);
    if !as_zero.read.get() || per == 0 {
        return false;
    }
    let least = q.mana_value(card);
    (1..)
        .map(|x| per * x)
        .take_while(|more| least + more <= MOST_MANA_VALUE_TRIED)
        .any(|more| f(&WithX { q, spell: card, more, read: std::cell::Cell::new(false) }, asker, card))
}

/// The permissions other than the card's own "you may cast this spell as though it had flash" that let `player` cast
/// `card` (`whole`, cast by `way` as itself, by what `by` names) now, at a time a sorcery couldn't have been cast (CR 601.3,
/// 307.5): each by the card that gives it - an effect's (`static_rules::flash_effects`), a permanent's static ability (Valley
/// Floodcaller), an alternative cost that says so (Primal Prayers) - or none for a rule of the spell's own (an instant, flash, a
/// way of its own cast whenever an instant could be). One entry for each card. Asked before the card moves to the stack, as the
/// offer asked it (`flash_permissions_as_cast`): a permission for "a spell with certain qualities" is judged on the spell it
/// would be, under its caster, with the effects that apply to it there (CR 601.2a, 601.3b): an opponent's card cast from exile is
/// an artifact spell under Encroaching Mycosynth's "nonland permanents you control are artifacts in addition to their other
/// types, and the same is true for permanent spells you control".
pub(crate) fn other_flash_permissions(cx: &mut Cx, player: PlayerId, card: ObjectId, whole: &'static CardDef, way: u8, by: Option<Grant>, alternative: Option<Grant>) -> Vec<Option<CardId>> {
    let granters = static_rules::flash_granters(cx);
    let (chars, sources) = flash_permissions_as_cast(cx, &granters, player, card, None, by);
    let mut others: Vec<Option<CardId>> = Vec::new();
    let mut add = |by: Option<CardId>| {
        if !others.contains(&by) {
            others.push(by);
        }
    };
    let own_way_at_instant_speed = way > 0 && whole.ways.get(way as usize - 1).is_some_and(|w| w.instant_speed);
    if chars.is(CardType::Instant) || chars.has(Keyword::Flash) || own_way_at_instant_speed {
        add(None);
    }
    for source in sources {
        add(Some(cx.cards().text_card(cx.s(), cx.s().obj(source))));
    }
    if let Some(grant) = alternative {
        add(Some(grant.ability.card));
    }
    others
}

/// The sources of the permissions that let `player` cast `spell` as though it had flash (CR 307.5, 601.3b, 702.8a), read
/// through `q`: a resolved effect's (`static_rules::flash_effects`: Teferi, Time Raveler's "sorcery spells", Progenitor's Icon's
/// "next spell of the chosen type"), and one of the `granters`' static abilities (`static_rules::flash_granters`: Valley Floodcaller's "noncreature
/// spells", Rattlechains's "Spirit spells"). Asked of the spell the card would be (`flash_permissions_as_cast`), or of the card
/// where it is where that is the same.
pub(crate) fn flash_permissions(cx: &Cx, q: &dyn Query, granters: &[crate::static_rules::RuleText], player: PlayerId, spell: ObjectId) -> Vec<ObjectId> {
    let chars = q.chars(spell);
    let mut by: Vec<ObjectId> = static_rules::flash_effects(cx, player).filter(|(_, spells)| spells.has(&chars)).map(|(source, _)| source).collect();
    by.extend(granters.iter().filter(|&&granter| static_rules::grants_flash(q, &[granter], player, spell)).map(|t| t.id));
    by
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::given_words_tests::{cx, game_with, put, BEAR, YOU};

    static ELF_SPELL: CardDef = CardDef { name: "Permission Elf Spell", types: TypeSet::of(&[CardType::Sorcery]), subtypes: SubtypeSet::of(&[Subtype::Elf]), ..CardDef::BLANK };

    /// CR 601.3b, 611.2c: "the next spell of the chosen type you cast this turn can be cast as though it had flash" is of a spell
    /// with that type, creature or not, that the effect's controller casts; the first one they cast uses up every such effect, and
    /// neither a spell of another type nor an opponent's does.
    #[test]
    fn the_next_spell_of_a_type_uses_up_each_permission_to_cast_it_as_though_it_had_flash() {
        let mut game = game_with(&[&ELF_SPELL]);
        let bear = put(&mut game, &BEAR);
        let elf = put(&mut game, &ELF_SPELL);
        let mut cx = cx(&mut game);
        for _ in 0..2 {
            cx.add_player_effect(YOU, bear, EffectKind::NextSpellAsThoughFlash(SpellsNamed::WithSubtype(Subtype::Elf)), Duration::EndOfTurn);
        }
        let by = |cx: &Cx, player, spell| flash_permissions(cx, cx, &[], player, spell).len();
        assert_eq!((by(&cx, YOU, elf), by(&cx, YOU, bear), by(&cx, PlayerId(1), elf)), (2, 0, 0));
        crate::cast::apply_next_spell_effects(&mut cx, YOU, bear);
        crate::cast::apply_next_spell_effects(&mut cx, PlayerId(1), elf);
        assert_eq!(by(&cx, YOU, elf), 2);
        crate::cast::apply_next_spell_effects(&mut cx, YOU, elf);
        assert_eq!(by(&cx, YOU, elf), 0);
    }

    /// CR 601.3b, 611.2c: "the next creature card you play this turn can be played as though it had flash" (Scout's Warning) is of a
    /// creature spell of any subtype. A sorcery, though an Elf, is none and leaves it; the first creature spell uses it up.
    #[test]
    fn the_next_spell_of_a_card_type_uses_up_the_permission_and_another_card_type_does_not() {
        let mut game = game_with(&[&ELF_SPELL]);
        let bear = put(&mut game, &BEAR);
        let elf = put(&mut game, &ELF_SPELL);
        let mut cx = cx(&mut game);
        let creature = SpellsNamed::WithType(TypeSet::of(&[CardType::Creature]));
        cx.add_player_effect(YOU, elf, EffectKind::NextSpellAsThoughFlash(creature), Duration::EndOfTurn);
        let by = |cx: &Cx, spell| flash_permissions(cx, cx, &[], YOU, spell).len();
        crate::cast::apply_next_spell_effects(&mut cx, YOU, elf);
        assert_eq!((by(&cx, bear), by(&cx, elf)), (1, 0));
        crate::cast::apply_next_spell_effects(&mut cx, YOU, bear);
        assert_eq!(by(&cx, bear), 0);
    }

    /// CR 508.1a, 611.2: "during any turn you attacked with this creature" is asked of the turn's attack declarations: by
    /// the permitted player, with that very object. Another creature's attack, or this one's under another player, opens
    /// nothing.
    #[test]
    fn a_permission_for_a_turn_you_attacked_with_a_creature_looks_for_that_attack() {
        for (declared, own, holds) in [(None, true, false), (Some(YOU), true, true), (Some(YOU), false, false), (Some(PlayerId(1)), true, false)] {
            let mut game = game_with(&[]);
            let this = put(&mut game, &BEAR);
            let other = put(&mut game, &BEAR);
            if let Some(active) = declared {
                let attacker = if own { this } else { other };
                let (serial, turn) = (game.log.len() as u32, game.state.turn.number);
                let event = Event::Attacks { attacker, defender: Target::Player(PlayerId(1)), known: 0, defending: PlayerId(1), required: false };
                game.log.push(history::Record { serial, turn, step: Step::DeclareAttackers, active, cause: Cause::Turn, event });
            }
            let held = play_condition_holds(&cx(&mut game), YOU, PlayCondition::AttackedWithThis(this));
            assert_eq!(held, holds, "declared by {declared:?}, with this creature: {own}");
        }
    }

    /// CR 601.3b, 611.2c: "the next spell you cast this turn can be cast as though it had flash" (Ride the Avalanche) is of a spell of
    /// any card type, and the first one its controller casts uses it up, whatever it is; an opponent's cast does not.
    #[test]
    fn the_next_spell_of_any_type_uses_up_the_permission_to_cast_it_as_though_it_had_flash() {
        let mut game = game_with(&[&ELF_SPELL]);
        let bear = put(&mut game, &BEAR);
        let elf = put(&mut game, &ELF_SPELL);
        let mut cx = cx(&mut game);
        let any = SpellsNamed::WithType(TypeSet::of(&CardType::ALL));
        cx.add_player_effect(YOU, bear, EffectKind::NextSpellAsThoughFlash(any), Duration::EndOfTurn);
        let by = |cx: &Cx, player, spell| flash_permissions(cx, cx, &[], player, spell).len();
        assert_eq!((by(&cx, YOU, elf), by(&cx, YOU, bear), by(&cx, PlayerId(1), elf)), (1, 1, 0));
        crate::cast::apply_next_spell_effects(&mut cx, PlayerId(1), elf);
        assert_eq!(by(&cx, YOU, elf), 1);
        crate::cast::apply_next_spell_effects(&mut cx, YOU, bear);
        assert_eq!(by(&cx, YOU, elf), 0);
    }

    /// CR 508.1a, 611.2: "during any turn you attacked with three or more creatures" counts the different creatures the
    /// permitted player declared this turn: a creature declared in two combats is one, one that has left still counts, and
    /// another player's declarations or an earlier turn's are not this player's this turn.
    #[test]
    fn a_permission_for_a_turn_you_attacked_with_enough_creatures_counts_each_creature_once() {
        let them = PlayerId(1);
        // Which of three creatures each declaration is of, who declared them, whether on this turn, and whether it is enough.
        for (declared, active, now, holds) in [
            (&[][..], YOU, true, false),
            (&[0, 1], YOU, true, false),
            (&[0, 1, 0], YOU, true, false),
            (&[0, 1, 2], YOU, true, true),
            (&[0, 1, 0, 2], YOU, true, true),
            (&[0, 1, 2], them, true, false),
            (&[0, 1, 2], YOU, false, false),
        ] {
            let mut game = game_with(&[]);
            let creatures = [0; 3].map(|_| put(&mut game, &BEAR));
            for &n in declared {
                let (serial, turn) = (game.log.len() as u32, game.state.turn.number);
                let event = Event::Attacks { attacker: creatures[n], defender: Target::Player(them), known: 0, defending: them, required: false };
                game.log.push(history::Record { serial, turn, step: Step::DeclareAttackers, active, cause: Cause::Turn, event });
            }
            if !now {
                game.state.turn.number += 1;
            }
            let held = play_condition_holds(&cx(&mut game), YOU, PlayCondition::AttackedWithAtLeastThisTurn(3));
            assert_eq!(held, holds, "{declared:?} declared by {active:?}, this turn: {now}");
        }
    }

    /// CR 508.1a, 611.2, 903.3: "during any turn you attacked with a commander" is asked of the permitted player's declarations
    /// this turn, each creature as it was declared: whoever owns the commander, whether it is still one, and a merged
    /// permanent with a commander among its components (CR 731.2). Another creature's attack, another player's or an
    /// earlier turn's opens nothing.
    #[test]
    fn a_permission_for_a_turn_you_attacked_with_a_commander_looks_for_a_commander_declared() {
        let them = PlayerId(1);
        // Who owns the attacker, whether it is a commander as it is declared and then, who declared it, whether on this turn.
        for (owner, declared_as, still, active, now, holds) in [
            (YOU, true, true, YOU, true, true),
            (them, true, true, YOU, true, true),
            (YOU, true, false, YOU, true, true),
            (YOU, false, true, YOU, true, false),
            (YOU, false, false, YOU, true, false),
            (YOU, true, true, them, true, false),
            (YOU, true, true, YOU, false, false),
        ] {
            let mut game = game_with(&[]);
            let attacker = put(&mut game, &BEAR);
            let commander = |game: &mut crate::Game, is: bool| {
                game.state.update_obj(attacker, |o| {
                    o.owner = owner;
                    o.commander_id = is.then_some(attacker);
                })
            };
            commander(&mut game, declared_as);
            let row = crate::ops::last_known_of(&mut cx(&mut game), attacker);
            let known = game.state.last_known_push(row);
            commander(&mut game, still);
            let (serial, turn) = (game.log.len() as u32, game.state.turn.number);
            let event = Event::Attacks { attacker, defender: Target::Player(them), known, defending: them, required: false };
            game.log.push(history::Record { serial, turn, step: Step::DeclareAttackers, active, cause: Cause::Turn, event });
            if !now {
                game.state.turn.number += 1;
            }
            let held = play_condition_holds(&cx(&mut game), YOU, PlayCondition::AttackedWithACommanderThisTurn);
            assert_eq!(held, holds, "{owner:?}'s, a commander then: {declared_as}, now: {still}, declared by {active:?}, this turn: {now}");
        }
    }

    /// "During any turn you attacked with a token" (Neyali, Suns' Vanguard): a token as it was declared (CR 508.1, 731.2d), by the
    /// permitted player, this turn, whatever it has become since.
    #[test]
    fn a_permission_for_a_turn_you_attacked_with_a_token_looks_for_a_token_declared() {
        let them = PlayerId(1);
        // Whether the attacker is a token as it is declared and then, who declared it, whether on this turn.
        for (declared_as, still, active, now, holds) in [
            (true, true, YOU, true, true),
            (true, false, YOU, true, true),
            (false, true, YOU, true, false),
            (false, false, YOU, true, false),
            (true, true, them, true, false),
            (true, true, YOU, false, false),
        ] {
            let mut game = game_with(&[]);
            let attacker = put(&mut game, &BEAR);
            game.state.update_obj(attacker, |o| o.token = declared_as);
            let row = crate::ops::last_known_of(&mut cx(&mut game), attacker);
            let known = game.state.last_known_push(row);
            game.state.update_obj(attacker, |o| o.token = still);
            let (serial, turn) = (game.log.len() as u32, game.state.turn.number);
            let event = Event::Attacks { attacker, defender: Target::Player(them), known, defending: them, required: false };
            game.log.push(history::Record { serial, turn, step: Step::DeclareAttackers, active, cause: Cause::Turn, event });
            if !now {
                game.state.turn.number += 1;
            }
            let held = play_condition_holds(&cx(&mut game), YOU, PlayCondition::AttackedWithATokenThisTurn);
            assert_eq!(held, holds, "a token then: {declared_as}, now: {still}, declared by {active:?}, this turn: {now}");
        }
    }
}
