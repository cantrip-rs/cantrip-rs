//! Trigger conditions and abilities many cards print.

use cantrip_api::*;

/// "Whenever this creature enlists a creature" (CR 702.154c): enlist's, kept with the keyword.
pub use crate::enlist::{THIS_ENLISTS, this_enlists};

/// "When this enters" (CR 603.6a): the entering object's own zone change onto the battlefield.
pub fn this_enters(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if *new == source && to.is(ZoneKind::Battlefield) => Fired::PLAIN,
        _ => None,
    }
}

/// "When this creature enters from a graveyard" (CR 603.6a, 400.7): its own zone change onto the battlefield, as the move says where it
/// came from. Unearthed, returned by a spell or played as a land from there counts; cast from the graveyard does not, for it then
/// enters from the stack. Triarch Praetorian and Oscorp Industries print this trigger.
pub fn this_enters_from_a_graveyard(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { from, .. } if from.is(ZoneKind::Graveyard) => this_enters(q, source, event),
        _ => None,
    }
}

/// "If it entered from your graveyard or you cast it from your graveyard" (CR 603.4): `permanent` entered from a graveyard of which
/// `you` are the owner (a graveyard is its owner's, CR 404.1), or `cast` - the cast from a graveyard of the spell it entered as, if
/// any - was `you` casting it from your graveyard.
fn from_your_graveyard(q: &dyn Query, you: PlayerId, permanent: ObjectId, from: Zone, cast: Option<&Cast>) -> bool {
    (from.is(ZoneKind::Graveyard) && q.obj(permanent).owner == you)
        || cast.is_some_and(|cast| cast.player == you && q.obj(cast.spell).owner == you)
}

/// "Whenever a [permanent] enters, if it entered from your graveyard or you cast it from your graveyard" (CR 603.2): about the
/// permanent, whatever it is and whoever controls it, the intervening "if" asked as the event is checked (CR 603.4), from the
/// history just before the entry; one that came from the stack entered as the spell that resolved (`ZoneChange::old`). Asked again
/// as the ability resolves by `entered_or_was_cast_from_graveyard_of`. Prized Amalgam and Grist, Voracious Larva print it.
pub fn a_permanent_enters_from_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, new, from, to, reason, .. } = event else { return None };
    if !to.is(ZoneKind::Battlefield) {
        return None;
    }
    let cast = if *reason == ZoneReason::Resolve { crate::history::cast_from_graveyard(q.history(), *old) } else { None };
    if from_your_graveyard(q, me.controller, *new, *from, cast) { Fired::about(Target::Object(*new)) } else { None }
}

/// "If it entered from your graveyard or you cast it from your graveyard" (CR 603.4) of a permanent that entered this turn, asked
/// from the history as the ability that `a_permanent_enters_from_your_graveyard` triggered resolves; `you` are its controller.
/// Prized Amalgam and Grist, Voracious Larva ask it.
pub fn entered_or_was_cast_from_graveyard_of(q: &dyn Query, you: PlayerId, permanent: ObjectId) -> bool {
    let history = q.history();
    let entered_from = history.select(EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Battlefield)).rev().find_map(|r| match r.event {
        Event::ZoneChange { new, from, .. } if new == permanent => Some(from),
        _ => None,
    });
    let cast = crate::history::cast_from_graveyard_as_it_entered(history, permanent);
    entered_from.is_some_and(|from| from_your_graveyard(q, you, permanent, from, cast))
}

/// "When this land enters untapped" (CR 603.6a, 603.6d): the land's own zone change to the battlefield, provided its
/// entering replacement effects left it untapped. Dwarven Mine, Gingerbread Cabin, Idyllic Grange and Federation Outpost
/// print this trigger.
pub fn this_enters_untapped(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    if this_enters(q, source, event).is_some() && !q.obj(source).tapped { Fired::PLAIN } else { None }
}

/// "Whenever a card is put into an opponent's graveyard from anywhere" (CR 603.2, 603.2c): each card of its own, by any zone change
/// into the graveyard of an opponent of the ability's controller, who is the subject ("that player"). Not a leaves-the-battlefield
/// trigger (CR 603.6c, 603.10a), so a card that goes together with the source is not looked back at. A token is no card, and neither
/// is a copy of a spell or of a card (CR 111.7, 707.10).
fn card_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Graveyard)
                && !q.obj(*new).token
                && !q.obj(*new).card_copy
                && q.state().opponents(me.controller).any(|p| p == to.player) =>
        {
            Fired::about(Target::Player(to.player))
        }
        _ => None,
    }
}

/// `card_put_into_an_opponents_graveyard` as a trigger. Bloodchief Ascension, Nihilith (from exile) and Duskmantle Guildmage ("this
/// turn", as a delayed trigger) print it.
pub const CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD: Trigger = when_asked(EventMask::ZONE_CHANGE, card_put_into_an_opponents_graveyard);

/// Whether another land came onto the battlefield under `that` player's control together with `land`. While triggers are looked for,
/// the history stops before the whole event, so a land of theirs that it has no arrival of on any turn is one that arrived in
/// this one (as `history::itself_while_it_entered_this_turn` reads it).
fn another_land_entered_with_it(q: &dyn Query, that: PlayerId, land: ObjectId) -> bool {
    let arrived_before = |id: ObjectId| {
        let arrivals = EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Battlefield);
        q.history().select(arrivals).any(|r| matches!(r.event, Event::ZoneChange { new, .. } if new == id))
    };
    q.permanents_of(that).into_iter().any(|id| {
        id != land && q.chars(id).is(CardType::Land) && q.obj(id).controlled_since == q.state().turn.number && !arrived_before(id)
    })
}

fn an_opponents_second_land_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Land) => {
            let that = q.controller(*new);
            let opponent = q.state().opponents(me.controller).any(|p| p == that);
            let another = || {
                crate::history::land_entered_under_control_this_turn(q.history(), that) || another_land_entered_with_it(q, that, *new)
            };
            if opponent && another() { Fired::about(Target::Player(that)) } else { None }
        }
        _ => None,
    }
}

/// "Whenever a land enters under an opponent's control, if that player had another land enter the battlefield under their control
/// this turn" (CR 603.2, 603.4): that opponent is the ability's subject. Two lands that enter together are each another land to the
/// other, so both trigger it, and the other land counts whatever has happened to it since. The "if" is asked here and not again
/// as the ability resolves: what has happened this turn stays so. Confounding Conundrum and Tunnel Ignus print it.
pub const AN_OPPONENTS_SECOND_LAND_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, an_opponents_second_land_enters);

/// "Whenever a creature card is put into an opponent's graveyard from anywhere" (CR 603.2c): `card_put_into_an_opponents_graveyard` for a
/// card that is a creature there; the card is the subject. Undead Alchemist asks it of the cards that come from a library.
pub fn creature_card_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    card_put_into_an_opponents_graveyard(q, me, event)?;
    match event {
        Event::ZoneChange { new, .. } if q.chars(*new).is(CardType::Creature) => Fired::about(Target::Object(*new)),
        _ => None,
    }
}

/// `creature_card_put_into_an_opponents_graveyard` as a trigger. Lazav, Dimir Mastermind and Profane Memento print it.
pub const CREATURE_CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD: Trigger =
    when_asked(EventMask::ZONE_CHANGE, creature_card_put_into_an_opponents_graveyard);

/// "Whenever this creature becomes tapped" (CR 701.26a, 603.2): by any path that taps it, a tap for mana or a cost included.
/// Gran-Gran and Hawkeye, Master Marksman print it.
pub fn this_becomes_tapped(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. } if *permanent == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this creature becomes untapped" (CR 701.26b, 603.2): the untap of this permanent itself, by any path that untaps
/// it. Ghostly Pilferer and Hollowsage print it.
pub fn this_becomes_untapped(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Untapped { permanent } if *permanent == source => Fired::PLAIN,
        _ => None,
    }
}

/// "When this creature becomes monstrous" (CR 701.37a-b): its own monstrosity, by any ability. A permanent already monstrous
/// doesn't become monstrous again, so no event comes. The ability carries the X of that monstrosity (CR 701.37c) as
/// `StackItem::data[0]`, which "up to X target" and "X damage divided" read too (`AbilityDef::counted_by_amount`). Alpha
/// Deathclaw, Wildfire Cerberus and Keepsake Gorgon print it; Hydra Broodmaster and Polukranos, World Eater read its X.
pub fn this_becomes_monstrous(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Monstrous { permanent, x, .. } if *permanent == source => Some(Fired { subject: Target::None, data: [*x, 0] }),
        _ => None,
    }
}

/// "When this creature enters or becomes monstrous" (CR 603.2, 603.6a, 701.37a): one triggered ability with two events. Alpha Deathclaw
/// and Protector of the Wastes print it.
pub fn this_enters_or_becomes_monstrous(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_enters(q, source, event).or_else(|| this_becomes_monstrous(q, source, event))
}

/// "Whenever a [subtype] an opponent controls becomes tapped" (CR 701.26a, 603.2), by any means; the permanent is the
/// subject. `SUBTYPE` is a `Subtype` as `u16` (`lands::sub`), read through the words of the source's text (CR 612.2).
/// Lifetap (Forest) and Lifeblood (Mountain) print it.
pub fn subtype_an_opponent_controls_becomes_tapped<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Tapped { permanent, .. } = event else { return None };
    let id = *permanent;
    if q.chars(id).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) && q.state().opponents(me.controller).any(|p| p == q.controller(id)) {
        return Fired::about(Target::Object(id));
    }
    None
}

/// "Whenever a [subtype] you control becomes tapped" (CR 701.26a, 603.2), by any means, attacking and a cost included; the permanent
/// is the subject. One that enters tapped does not become tapped (CR 603.2e). `SUBTYPE` is a `Subtype` as `u16` (`lands::sub`), read
/// through the words of the source's text (CR 612.2). Judge of Currents (Merfolk) and Magda, Brazen Outlaw (Dwarf) print it.
pub fn subtype_you_control_becomes_tapped<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Tapped { permanent, .. } = event else { return None };
    let id = *permanent;
    if q.controller(id) == me.controller && q.chars(id).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) {
        return Fired::about(Target::Object(id));
    }
    None
}

/// "Whenever a creature you control becomes tapped" (CR 701.26a, 603.2), by any means, attacking and a cost included; the creature is
/// the subject. One that enters tapped does not become tapped (CR 603.2e). Each creature is its own trigger, and "one or more creatures
/// you control become tapped" is `once_per_batch` (CR 603.2c). Quest for Renewal and Rewrite History print it, and Captain America,
/// Living Legend adds to it. The `listens` mask is `EventMask::TAPPED`.
pub fn creature_you_control_becomes_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. } if q.controller(*permanent) == me.controller && q.chars(*permanent).is(CardType::Creature) => {
            Fired::about(Target::Object(*permanent))
        }
        _ => None,
    }
}

/// Whenever the attached permanent becomes tapped (CR 701.26a, 603.2), by any means; the permanent is the subject.
/// Psychic Venom, Blight and Hawkeye's Bow print this trigger for an enchanted land and equipped creature respectively.
pub fn attached_permanent_becomes_tapped(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. } if q.attached_to(source) == Some(*permanent) => Fired::about(Target::Object(*permanent)),
        _ => None,
    }
}

/// "Whenever you tap an untapped creature an opponent controls" (CR 701.26a, 603.2): the creature became tapped (an event is
/// emitted only when an untapped permanent is tapped, so a tapped one is never tapped again), it is a creature an opponent of
/// this source's controller controls, and the player who tapped it - whose effect, cost or attack declaration did - is the
/// source's controller. The creature is the subject, one event for each creature of a "tap all", so a trigger that is not
/// `once_per_batch` triggers once for each (CR 603.2c). Solitary Sanctuary, Icewrought Sentry, Hylda of the Icy Crown and
/// Sharae of Numbing Depths print it.
pub fn you_tap_an_untapped_creature_an_opponent_controls(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Tapped { permanent, player } = event else { return None };
    let id = *permanent;
    if *player == me.controller && q.chars(id).is(CardType::Creature) && q.state().opponents(me.controller).any(|p| p == q.controller(id)) {
        return Fired::about(Target::Object(id));
    }
    None
}

/// "Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker" (CR 603.2, 701.26a): the
/// attackers are tapped as they are declared (CR 508.1f), before they are attacking creatures (CR 508.1k), and one with vigilance
/// may be tapped for mana as the costs to attack are paid (CR 508.1i). A creature tapped for enlist is not itself an attacker (CR
/// 702.154a), and an attacker tapped later in combat is no longer being declared. What the creature was doing as it was tapped can't
/// change by the time the ability resolves, so the "if" is asked once. Rhoda, Geist Avenger and Verity Circle print it.
pub fn opponents_creature_becomes_tapped_other_than_as_a_declared_attacker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. }
            if q.chars(*permanent).is(CardType::Creature)
                && q.controller(*permanent) != me.controller
                && !q.is_being_declared_as_attacker(*permanent) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever another creature or planeswalker you control enters" (CR 603.6a): a different permanent that entered
/// the battlefield under this source's controller's control, and is a creature or planeswalker as it entered. Liliana
/// the Faultless and Liliana the Repentant print it.
pub fn another_creature_or_planeswalker_you_control_enters(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != source
                && to.is(ZoneKind::Battlefield)
                && q.controller(*new) == q.controller(source)
                && {
                    let chars = q.chars(*new);
                    chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
                } =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "When this enters, if it was cast" (CR 603.4, 603.6a), with no "you": the permanent entered as the spell that resolved, and
/// that spell was cast, by anyone - the history says so. A permanent put onto the battlefield, or a copy of a permanent spell (a
/// token, CR 707.10f), was not cast. Whose control it entered under, and who controls the ability or a copy of it, does not
/// matter, and the fact cannot change once it triggers, so the trigger alone is the whole condition. Doomsday Excruciator and
/// Anti-Venom, Horrifying Healer print it. "If you cast it" is `THIS_ENTERS` with the condition `if_you_cast_it`.
pub fn this_enters_if_it_was_cast(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, new, to, reason: ZoneReason::Resolve, .. }
            if *new == source && to.is(ZoneKind::Battlefield) && q.history().cast_of(*old).is_some() =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "When this enters, if you cast it" (CR 603.4, 109.5, 603.3a), the intervening "if" of a `THIS_ENTERS` ability: the ability's
/// controller is the player who cast the spell this permanent was (`history::cast_of`, the caster recorded as it became cast,
/// CR 601.2i - whoever owns the card). Asked as it triggers, where "you" is the permanent's controller as it entered, so a spell
/// cast by one player and taken over on the stack (Invert Polarity) enters under a player who did not cast it, and nothing
/// triggers; and asked again as it resolves (CR 603.4), where "you" is the controller of the ability on the stack, so a copy of
/// it put on the stack by another player (Return the Favor, CR 707.10) does nothing. A permanent put onto the battlefield, or a
/// copy of a permanent spell (a token, CR 707.10f), was not cast. Tiamat, Lutri, The One Ring and Uldaros Theorix print it; Ran
/// and Shaw ask it with more conditions.
pub fn if_you_cast_it(q: &dyn Query, asker: &Asker) -> bool {
    crate::history::cast_of(q, asker.source).is_some_and(|cast| cast.player == asker.controller)
}

/// "If there are cards exiled with this" (CR 607.2a), a `condition`: a card its linked ability exiled is still in exile (CR 400.7).
/// Valakut Exploration, Evercoat Ursine and Mnemonic Betrayal print it as an intervening "if" (CR 603.4); Soul Foundry's and
/// Prototype Portal's "{X}, where X is the exiled card's mana value" can't be paid without one (the Prototype Portal ruling).
pub fn a_card_is_exiled_with_this(q: &dyn Query, asker: &Asker) -> bool {
    !q.exiled_with(q.linked_to(asker)).is_empty()
}

/// "Whenever this creature attacks for the first time each turn" (CR 508.1, 603.2): it was declared as an attacker and no
/// earlier declaration this turn had it attack - the history is as it was just before this event, so it holds the earlier
/// ones only. A trigger condition, not a limit on how often the ability triggers (CR 603.2d: Isshin doubles it). Aurelia, the
/// Warleader and Fear of Missing Out print it.
pub fn this_attacks_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker == me.source && !q.history().attacked_this_turn(me.source) => Fired::PLAIN,
        _ => None,
    }
}

/// `this_attacks_for_the_first_time_each_turn` as a trigger condition.
pub const THIS_ATTACKS_FOR_THE_FIRST_TIME_EACH_TURN: Trigger =
    when_asked(EventMask::ATTACKS, this_attacks_for_the_first_time_each_turn).for_the_first_time();

/// "Whenever a creature you control becomes the target of a spell or ability an opponent controls" (CR 115.1, 603.2c): each
/// creature you control that becomes a target is its own event, so a spell naming two of them triggers it twice; the
/// creature is the event's subject. Only a creature on the battlefield is "a creature you control" (a creature spell is
/// not), and only a spell or ability one of this permanent's controller's opponents controls counts. MACO Strike Team,
/// Pawpatch Recruit and Shapers' Sanctuary print it.
pub fn your_creature_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, .. }
            if q.state().opponents(me.controller).any(|p| p == *controller)
                && q.is_on_battlefield(*t)
                && q.controller(*t) == me.controller
                && q.chars(*t).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

/// `your_creature_targeted_by_an_opponent` as a trigger condition.
pub const YOUR_CREATURE_TARGETED_BY_AN_OPPONENT: Trigger = when_asked(EventMask::BECAME_TARGET, your_creature_targeted_by_an_opponent);

/// "Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls" (CR 115.1, 603.2c):
/// the source's controller is the target as a player, or a permanent they control on the battlefield is the target, and the
/// spell or ability naming it is an opponent's. Each thing named is its own event, so each triggers it. The subject is that
/// spell, or the ability (`Target::Ability`); `data` holds its controller and its object, as ward's trigger does, so the
/// effect can ask that controller to pay. Leovold, Emissary of Trest and Unsettled Mariner print it.
pub fn you_or_your_permanent_targeted_by_an_opponent(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::BecameTarget { target, by, controller, ability, serial, .. } = event else { return None };
    let you = q.controller(source);
    if *controller == you {
        return None;
    }
    let yours = match target {
        Target::Player(p) => *p == you,
        Target::Object(id) => crate::targets::permanent(q, *id) && q.controller(*id) == you,
        _ => false,
    };
    if !yours {
        return None;
    }
    Some(Fired { subject: if *ability { Target::Ability(*serial) } else { Target::Object(*by) }, data: [controller.0 as u32, by.0] })
}

/// "Whenever a creature becomes the target of a spell or ability" (CR 115.1, 603.2c): a creature on the battlefield, whoever
/// controls it and whoever controls the spell or ability. Each creature that becomes a target is its own event, and the creature
/// is the event's subject. Cowardice and Horobi, Death's Wail print it.
pub fn a_creature_becomes_the_target(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), .. } if q.is_on_battlefield(*t) && q.chars(*t).is(CardType::Creature) => {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

pub const A_CREATURE_BECOMES_THE_TARGET: Trigger = when(EventMask::BECAME_TARGET, a_creature_becomes_the_target);

/// Valiant: "Whenever this creature becomes the target of a spell or ability you control for the first time each turn"
/// (CR 115.1, 603.2): the creature became the target of something its controller controls, and no earlier event this turn
/// made it the target of something they control - the history is as it was just before this event, so it holds the earlier
/// ones only. A copy of a spell, and a spell or ability whose target was changed to it, make it a target too. Emberheart
/// Challenger and Heartfire Hero print it.
pub fn valiant(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::BecameTarget { target: Target::Object(t), controller, .. } = event else { return None };
    if *t != me.source || *controller != me.controller {
        return None;
    }
    let before = q.history().this_turn().iter().any(|r| {
        matches!(r.event, Event::BecameTarget { target: Target::Object(o), controller: c, .. } if o == me.source && c == me.controller)
    });
    if before { None } else { Fired::PLAIN }
}

/// Valiant as a trigger condition: `triggered(VALIANT, ..)`.
pub const VALIANT: Trigger = when_asked(EventMask::BECAME_TARGET, valiant).for_the_first_time();

/// "Whenever this creature becomes the target of a spell you control" (CR 115.1, 603.2): a spell (not an ability) that this
/// creature's controller cast, targeting this creature as it is put on the stack. Illuminator Virtuoso and Stormchaser Drake print it.
pub fn targeted_by_a_spell_you_control(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, ability: false, .. } if *t == me.source && *controller == me.controller => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever this creature becomes the target of a spell or ability for the first time each turn" (CR 115.1, 603.2): the creature
/// became the target of a spell or an ability, whoever controls it, and no earlier event this turn made it the target of one. The
/// history is as it was just before this event (the same test `valiant` makes for its controller). Glyph Keeper, Jetting
/// Glasskite, Kira, Great Glass-Spinner (which grants it) and Shimmering Glasskite print it; use it as
/// `when(EventMask::BECAME_TARGET, first_targeting_each_turn).for_the_first_time()`.
pub fn first_targeting_each_turn(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::BecameTarget { target: Target::Object(t), by, ability, serial, .. } = event else { return None };
    if *t != source {
        return None;
    }
    let before = q.history().this_turn().iter().any(|r| {
        matches!(r.event, Event::BecameTarget { target: Target::Object(o), .. } if o == source)
    });
    if before {
        return None;
    }
    Fired::about(if *ability { Target::Ability(*serial) } else { Target::Object(*by) })
}

/// "counter that spell or ability" (CR 701.6a): the spell or ability the trigger names is countered, as ward counters the one
/// it names (`ward_counter`); one that has left the stack is not countered. The effect of `first_targeting_each_turn`'s triggers.
pub fn counter_that_spell_or_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_api::intrinsic::ward_counter(g, item);
    Ok(())
}

/// An intervening "if this [permanent] is tapped" (CR 603.4), checked as the ability triggers and again as it resolves; a
/// permanent that has left the battlefield is judged by the status it last had there (CR 608.2h). Mana Vault and Kona, Rescue
/// Beastie print it.
pub fn this_is_tapped(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).tapped
}

/// An intervening "if it had [one or more] counters on it" (CR 603.4), counters of any kind: checked as the ability triggers and
/// again as it resolves, a permanent that has left the battlefield judged as it last was there (CR 603.10a, 608.2h), so with none
/// there is no trigger and no target is asked. Iron Apprentice, Scolding Administrator, Ambitious Augmenter and The Ozolith
/// ("if The Ozolith has counters on it") print it.
pub fn this_has_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).has_counters()
}

/// "Survival \u{2014} At the beginning of your second main phase, if this creature is tapped, [effect]" (an ability word, CR 207.2c:
/// it has no rules meaning). The condition is an intervening "if" (CR 603.4), checked as it triggers and again as it resolves.
/// Kona, Rescue Beastie, Cautious Survivor and Defiant Survivor print it.
pub const fn survival(effect: Effect, text: &'static str) -> AbilityDef {
    triggered(YOUR_SECOND_MAIN_PHASE, effect, text).condition(this_is_tapped)
}

/// An intervening "if you control two or more tapped creatures" (CR 603.4), checked as the ability triggers and again as it
/// resolves, so it does nothing if they have untapped or died by then. Dawnstrike Vanguard and Flight-Deck Coordinator print it.
pub fn you_control_two_or_more_tapped_creatures(q: &dyn Query, asker: &Asker) -> bool {
    crate::tapped_creatures_you_control(q, asker.controller) >= 2
}

/// An intervening "if you control two or more [subtype]s" (CR 603.4), as the subtype's number (`lands::sub`), read through the
/// source's own text (CR 612.2): checked as the ability triggers and again as it resolves, the permanents need not be the same ones.
/// Ubul Sar Gatekeepers and Saruli Gatekeepers (Gates), Gwyllion Hedge-Mage (Plains, Swamps) and Selkie Hedge-Mage (Forests,
/// Islands) print it.
pub fn you_control_two_or_more<const SUBTYPE: u16>(q: &dyn Query, asker: &Asker) -> bool {
    let subtype = crate::lands::word(q, asker.source, SUBTYPE);
    crate::permanents_with_subtype_you_control(q, asker.controller, subtype) >= 2
}

/// An intervening "if you control three or more creatures" (CR 603.4), checked as the ability triggers and again as it
/// resolves, off the board as it stands: the creatures need not be the same ones. Dundoolin Weaver and Leonin Vanguard print it.
pub fn you_control_three_or_more_creatures(q: &dyn Query, asker: &Asker) -> bool {
    crate::creatures_you_control(q, asker.controller) >= 3
}

/// An intervening "if it's on the battlefield" (CR 603.4), checked as the ability triggers and again as it resolves: the
/// permanent is still the object that triggered (CR 400.7) and has not left. Animate Dead and Necromancy print it.
pub fn this_is_on_the_battlefield(q: &dyn Query, asker: &Asker) -> bool {
    q.is_on_battlefield(asker.source) && q.obj(asker.source).became.is_none()
}

/// "Whenever a token you control enters" / "whenever one or more tokens you control enter" (CR 603.6a): a token under the
/// source's controller's control as it entered, however it was made (created, or a copy of a permanent spell). The event's
/// subject is the token, so a batch that entered together is the subjects of the matching events (CR 603.2c). Belladonna
/// Took and Caretaker's Talent print it.
pub fn token_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.obj(*new).token && q.controller(*new) == me.controller =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a creature token you control enters" (CR 603.6a): `token_you_control_enters` for a token that entered as a creature
/// (CR 111.1, 205.2a). The event's subject is the token. Anointer Priest, Securitron Squadron and Nesting
/// Dovehawk print it.
pub fn creature_token_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, .. } if q.chars(*new).is(CardType::Creature) => token_you_control_enters(q, me, event),
        _ => None,
    }
}

/// The card types `nontoken_you_control_enters` and `another_nontoken_you_control_enters` are parameterised by (`CardType as u8`).
pub const ARTIFACT_TYPE: u8 = CardType::Artifact as u8;
pub const CREATURE_TYPE: u8 = CardType::Creature as u8;

/// "Whenever a nontoken [artifact or creature] you control enters" (CR 603.6a): a permanent of card type `TYPE`
/// (`ARTIFACT_TYPE`, `CREATURE_TYPE`) that is not a token, under the source's controller's control as it entered. It
/// includes the source itself when that enters as such a permanent. The entering permanent is the event's subject.
/// Weapons Manufacturing and Conquest Mission (artifacts), and Flameshadow Conjuring, Life Finds a Way (with power 4 or greater),
/// Minion Reflector and Molten Echoes (of the chosen type) (creatures) print it.
pub fn nontoken_you_control_enters<const TYPE: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && !q.obj(*new).token
                && q.chars(*new).types.0 & (1 << TYPE) != 0 =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever another nontoken [artifact or creature] you control enters" (CR 603.6a): `nontoken_you_control_enters`
/// other than the source. Arni, Humble Scribe (creatures) and Ultron, Artificial Malevolence (artifacts) print it.
pub fn another_nontoken_you_control_enters<const TYPE: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, .. } if *new == me.source => None,
        _ => nontoken_you_control_enters::<TYPE>(q, me, event),
    }
}

/// "Whenever this permanent or another nontoken [subtype] you control enters" (CR 603.6a), `SUBTYPE` a `Subtype` as `u16`
/// (`lands::sub`): the source itself, token or not, or another permanent with that type that is no token, under the
/// source's controller's control as it entered. "Nontoken" qualifies only "another [subtype]". The type is read through the
/// words of the source's text (CR 612.2). The trigger is about the permanent that entered (`StackItem::subject`). Fíli the
/// Pathfinder (Dwarves) and Arahbo, the First Fang (Cats) print it.
pub fn this_or_another_nontoken_of_subtype_you_control_enters<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && Which::ThisOrAnother.admits(me.source, *new, || {
                    q.controller(*new) == me.controller
                        && !q.obj(*new).token
                        && q.chars(*new).has_subtype(crate::lands::word(q, me.source, SUBTYPE))
                }) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a card leaves your graveyard" (CR 603.2c, 603.10a): each card leaving the ability's controller's graveyard is
/// its own event, even when several leave together. The subject is the card as it was there; tokens and copies are not
/// cards (CR 108.2, 111.6). Hologram Stalker prints it; Hardened Academic, Blastoneuron and Owlin Historian print "one or
/// more", using the same matcher with `.once_per_batch()` to group simultaneous departures.
pub fn cards_leave_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if *from == Zone::graveyard(me.controller) && !q.obj(*old).token && !q.obj(*old).card_copy =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Whenever a card leaves your graveyard": add `.once_per_batch()` only for "one or more".
pub const CARDS_LEAVE_YOUR_GRAVEYARD: Trigger = when_asked(EventMask::ZONE_CHANGE, cards_leave_your_graveyard);

/// "When[ever] a creature is put into your graveyard from the battlefield" (CR 603.10a, 404.1): a permanent that was a creature
/// as it left, a token too, going to the graveyard of the ability's controller, who is its owner whoever controlled it. The
/// subject is that permanent. Every card with recover (CR 702.59a, `recover::ability`) has it, and Enduring Renewal prints the same
/// words.
pub const CREATURE_PUT_INTO_YOUR_GRAVEYARD_FROM_THE_BATTLEFIELD: Trigger =
    when_asked(EventMask::ZONE_CHANGE, creature_put_into_your_graveyard_from_the_battlefield);

fn creature_put_into_your_graveyard_from_the_battlefield(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && *to == Zone::graveyard(me.controller) && q.chars(*old).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Whenever a nontoken creature is put into your graveyard from the battlefield" (CR 603.10a, 404.1): a creature that was not a token,
/// as it left the battlefield, going to the graveyard of the ability's controller, who is its owner whoever controlled it. The
/// subject is that creature. Field of Souls and Purgatory print it.
pub const NONTOKEN_CREATURE_PUT_INTO_YOUR_GRAVEYARD_FROM_THE_BATTLEFIELD: Trigger =
    when_asked(EventMask::ZONE_CHANGE, nontoken_creature_put_into_your_graveyard_from_the_battlefield);

fn nontoken_creature_put_into_your_graveyard_from_the_battlefield(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let creature = dying_into_your_graveyard(q, me, event, |q, old| !q.obj(old).token && q.chars(old).is(CardType::Creature))?;
    Fired::about(Target::Object(creature))
}

/// "Whenever [one or more] [type] cards are put into your graveyard from anywhere" (CR 603.2c): each object that
/// arrives in the ability's controller's graveyard, from any zone, that is a card of that type there - a card, so not a
/// token (CR 111.1), even one that was a land or a creature a moment before. "From anywhere" is never a
/// leaves-the-battlefield ability (CR 603.6c): the source has to be there after the event. "One or more" adds
/// `.once_per_batch()`: one trigger for the cards that arrive together (The Gitrog Monster's ruling).
fn type_cards_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event, card_type: CardType) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *to == Zone::graveyard(me.controller) && !q.obj(*new).token && q.chars(*new).is(card_type) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever one or more land cards are put into your graveyard from anywhere": The Gitrog Monster, Titania, Voice of Gaea
/// and Turntimber Sower print it.
pub fn land_cards_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    type_cards_put_into_your_graveyard(q, me, event, CardType::Land)
}

/// "Whenever a card is put into your graveyard from anywhere" (CR 603.2, 109.5): any zone change into the graveyard of the ability's
/// controller, the ability being about the card there (`Fired::about`). "From anywhere" is no leaves-the-battlefield trigger (CR
/// 603.6c), so a permanent does not see itself arrive. Each card of a group is its own event (CR 603.2c), and a token is no card (CR
/// 111.7). Quest for Ancient Secrets and Tamiyo, the Moon Sage's emblem print it.
pub fn a_card_is_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if *to == Zone::graveyard(me.controller) && !q.obj(*new).token => Fired::about(Target::Object(*new)),
        _ => None,
    }
}

/// "Whenever one or more creature cards are put into your graveyard from anywhere": Robot Domination, Sefris of the Hidden
/// Ways and Voracious Brood print it.
pub fn creature_cards_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    type_cards_put_into_your_graveyard(q, me, event, CardType::Creature)
}

/// "Whenever [one or more] [type] cards are put into your graveyard from your library" (CR 603.2c, 603.10): each card of
/// that type that moves from the ability's controller's library to their graveyard - milled or otherwise - and is that type
/// there. The subject is the card in the graveyard (CR 400.7e), so a resolution that does something to "them" or "one of
/// them" finds the batch's cards (`Game::event_objects`). A card put into an opponent's graveyard, or into yours from
/// anywhere else, does not trigger it. "One or more" adds `.once_per_batch()`: one trigger for the cards that arrive
/// together (a single mill; Colossal Grave-Reaver's ruling).
fn type_cards_put_into_your_graveyard_from_your_library(q: &dyn Query, me: &Asker, event: &Event, card_type: CardType) -> Option<Fired> {
    cards_put_into_your_graveyard_from_your_library(q, me, event)
        .filter(|_| matches!(event, Event::ZoneChange { new, .. } if q.chars(*new).is(card_type)))
}

/// "Whenever one or more land cards are put into your graveyard from your library": Hedge Shredder prints it; Pedantic
/// Learning prints "a land card" (no `.once_per_batch()`).
pub fn land_cards_put_into_your_graveyard_from_your_library(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    type_cards_put_into_your_graveyard_from_your_library(q, me, event, CardType::Land)
}

/// "Whenever one or more creature cards are put into your graveyard from your library": Colossal Grave-Reaver, Sidisi, Brood
/// Tyrant and Unshakable Tail print it.
pub fn creature_cards_put_into_your_graveyard_from_your_library(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    type_cards_put_into_your_graveyard_from_your_library(q, me, event, CardType::Creature)
}

/// "Whenever one or more cards are put into your graveyard from your library" (CR 603.2c, 603.10), whatever their types: the
/// zone change the typed triggers above narrow. Polluted Cistern prints it.
pub fn cards_put_into_your_graveyard_from_your_library(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, .. } if *from == Zone::library(me.controller) && *to == Zone::graveyard(me.controller) => {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a creature card leaves your graveyard" (CR 603.10a): `cards_leave_your_graveyard`, narrowed to cards that
/// were creatures in that graveyard, not what they become. Along the Crooked Way prints it; Desecrated Tomb prints the
/// "one or more" form with `.once_per_batch()`.
pub fn creature_card_leaves_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = cards_leave_your_graveyard(q, me, event)?;
    q.chars(fired.subject.object()?).is(CardType::Creature).then_some(fired)
}

/// "Whenever [a permanent] you control leaves the battlefield during your turn" (CR 603.6c, 603.10a), looked back on: the
/// permanent that left, under the source's controller's control as it last was on the battlefield, to whichever zone it went,
/// while it is that controller's turn. The caller narrows it (another permanent, a type). Suki, Courageous Rescuer and
/// Oni-Cult Anvil print it.
pub fn permanent_you_control_left_on_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<ObjectId> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield) && q.obj(*old).controller == me.controller && q.state().turn.active == me.controller =>
        {
            Some(*old)
        }
        _ => None,
    }
}

/// Landfall (CR 207.2c): a land entering the battlefield under your control, by any means. Icetill Explorer and
/// Tireless Tracker print it.
pub fn landfall(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.chars(*new).is(CardType::Land) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// Landfall carrying the entering land as the subject (CR 207.2c, 603.6a), for an ability that asks about "that land" as it
/// resolves: its last known characteristics (CR 608.2h) if it has left by then. Koth, the Geomancer and Emeria Shepherd print it.
pub fn landfall_about_that_land(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match (landfall(q, me, event), event) {
        (Some(_), Event::ZoneChange { new, .. }) => Fired::about(Target::Object(*new)),
        _ => None,
    }
}

/// "When you unlock this door" on the Room's right half (CR 709.5h): the Room permanent was given that half's unlocked
/// designation by its controller, whether as it entered because the half was cast (CR 709.5d) or after (CR 709.5e-f).
/// Ritual Chamber, Awakening Hall and Cadaver Lab print it.
pub fn you_unlock_this_right_door(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    you_unlock_this_door(q, source, event, DOOR_RIGHT)
}

/// "When you unlock this door" on the Room's left half (CR 709.5h): the same, for the left door. Roaring Furnace, Bottomless
/// Pool and Surgical Suite print it.
pub fn you_unlock_this_left_door(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    you_unlock_this_door(q, source, event, DOOR_LEFT)
}

fn you_unlock_this_door(q: &dyn Query, source: ObjectId, event: &Event, door: u8) -> Option<Fired> {
    match event {
        Event::DoorUnlocked { permanent, door: unlocked, player } if *permanent == source && *unlocked == door && *player == q.controller(source) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you fully unlock a Room" (CR 709.5i): the Room permanent has one unlocked designation and gets the other, or has
/// neither and gains both. Read as the unlock is matched, a Room that now has both doors unlocked after the event gave it one
/// of them (an unlock of a door it already had triggers nothing: `unlock_door` records no event). Cult Healer and Ghostly
/// Dancers print it, with eerie.
pub fn you_fully_unlock_a_room(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DoorUnlocked { permanent, player, .. }
            if *player == me.controller && q.state().obj(*permanent).marks.doors == DOOR_LEFT | DOOR_RIGHT =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever an enchantment you control enters" (CR 603.6a): any enchantment, this one included, under your control as it
/// entered, the Room permanents among them. Eerie, Rimefur Reindeer and Slumbering Keepguard print it.
pub fn enchantment_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.chars(*new).is(CardType::Enchantment) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// Eerie (an ability word): "Whenever an enchantment you control enters and whenever you fully unlock a Room" (CR 603.2,
/// 603.6a, 709.5i). Several enchantments entering together each trigger it (the 2024-09-20 ruling).
pub fn eerie(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    enchantment_you_control_enters(q, me, event).or_else(|| you_fully_unlock_a_room(q, me, event))
}

/// "When you cast this spell" (CR 603.2, 601.2i): the spell itself, from wherever it was cast. Sage of the Skies and
/// every cascade card print it.
pub fn cast_this_spell(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you draw a card" (CR 121.2, 603.2c): the source's controller drew. Sheoldred, the Apocalypse, Teferi, Hero of
/// Dominaria's emblem and Shang-Chi and the Ten Rings print it.
pub fn you_draw_a_card(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever an opponent draws a card" (CR 121.2, 603.2c): once for each card an opponent of the source's controller draws
/// (a draw a replacement effect replaced was not made, CR 614.6), that player the trigger's subject. Sheoldred, the
/// Apocalypse and Consecrated Sphinx print it.
pub fn an_opponent_draws_a_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if q.state().opponents(me.controller).any(|o| o == *player) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Whenever a player draws a card" (CR 121.2, 603.2c): once for each card any player draws (a draw a replacement effect
/// replaced was not made, CR 614.6), that player the trigger's subject. Spiteful Visions and Phyrexian Tyranny print it.
pub fn a_player_draws_a_card(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Whenever you gain life" (CR 119.3, 603.2): one trigger for each time the source's controller gains life, and none
/// when none is gained (a gain of 0, or life that can't be gained, CR 119.7). Ajani Resolute (and its Pridemate token) and
/// Amalia Benavides Aguirre print it, and Professor Dellian Fel's emblem and Sanguine Bond read the amount ("that
/// much"): the trigger's `data[0]` is the life gained.
pub fn you_gain_life(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta, .. } if *delta > 0 && *player == me.controller => {
            Some(Fired { subject: Target::None, data: [*delta as u32, 0] })
        }
        _ => None,
    }
}

/// "Whenever you complete a dungeon" (CR 309.7): this ability's controller completes one, which happens as the dungeon card is removed
/// from the game, its last room's ability having left the stack (CR 704.5t). Loot Dispute and Dungeon Crawler print it.
fn you_complete_a_dungeon(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DungeonCompleted { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you get one or more {E}" (CR 107.14, 122.1, 603.2): one trigger for each time energy counters are put on the
/// source's controller - each placement is one `Event::PlayerCountersPut` of energy, however many it puts, as many as the
/// replacement effects left (CR 614.1a) - and none when none are put. Paying {E} (CR 107.14) is not getting it, and an
/// opponent's {E} is not yours. The trigger's `data[0]` is how many were put, for "that much". Fabrication Module,
/// Territorial Gorger, Aether Revolt and Brotherhood Scribe print it.
pub fn you_get_energy(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::PlayerCountersPut { player, kind: PlayerCounter::Energy, amount, .. } if *player == me.controller => {
            Some(Fired { subject: Target::None, data: [*amount, 0] })
        }
        _ => None,
    }
}

/// "Whenever you lose life" (CR 119.3, 603.2): one trigger for each time the source's controller loses life, and none when
/// none is lost (a loss of 0, or life that can't be lost, CR 119.8). Oath of Lim-Dul and Marina Vendrell's Grimoire print it
/// and read the amount ("that many", "for each 1 life you lost"): the trigger's `data[0]` is the life lost.
pub fn you_lose_life(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta, .. } if *delta < 0 && *player == me.controller => {
            Some(Fired { subject: Target::None, data: [delta.unsigned_abs(), 0] })
        }
        _ => None,
    }
}

/// "Whenever you gain or lose life" (CR 119.3, 603.2): one trigger for each time the source's controller gains or loses life, and none
/// when none changes (an amount of 0, or life that can't be gained or lost, CR 119.7); the trigger's `data[0]` is the amount. A gain
/// or loss "for each" thing is one event, so one trigger (the ruling). Wax-Wane Witness and Moonstone Harbinger print it.
pub fn you_gain_or_lose_life(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta, .. } if *delta != 0 && *player == me.controller => {
            Some(Fired { subject: Target::None, data: [delta.unsigned_abs(), 0] })
        }
        _ => None,
    }
}

/// "When the Nth [kind] counter is put on this permanent" (CR 122.6, 603.2): counters of kind `KIND` (`CounterKind::Plan
/// as u8`) were put on it and the Nth was among them - it had fewer than N before and has N or more now, as the event
/// records (`total`). So it triggers once however many are put at once (CR 603.2c), not for a counter after the Nth,
/// whatever a replacement made the number (doubling), for a permanent that enters with N or more of them (CR 122.6), and
/// again if counters were removed and the Nth is put once more, as a Saga's chapters count (CR 715.2b). Political
/// Triumph, Death to Our Enemies and the other Plans print it with plan counters; Shang-Chi and the Ten Rings with +1/+1
/// counters.
pub fn nth_counter_put_on_this<const KIND: u8, const N: i32>(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind, amount, total, .. } if *object == me.source && *kind as u8 == KIND && total - amount < N && *total >= N => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you put one or more +1/+1 counters on this creature" (CR 122.6, 603.2c): the player who put them is the event's,
/// so counters an opponent's spell or ability puts on it do not trigger the ability, while ones its controller puts there do;
/// it triggers once however many are put at once, and the number put is carried in `data[0]`. The `listens` mask is
/// `EventMask::COUNTERS`. Exemplar of Light and Chekov and McCoy print it.
pub fn you_put_plus_one_counters_on_this(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::PlusOne, amount, by, .. } if *object == me.source && *amount > 0 && *by == me.controller => {
            Some(Fired { subject: Target::Object(me.source), data: [*amount as u32, 0] })
        }
        _ => None,
    }
}

/// "Whenever one or more +1/+1 counters are put on a creature you control" (CR 122.6, 603.2c, 603.10): put by anyone - this
/// ability's controller, an opponent's spell, a permanent entering with them (CR 122.6, the rulings of Simic Ascendancy and
/// Wildwood Scourge) - on a permanent that was a creature immediately after they were put (CR 603.10): the event's `types`,
/// which a card in another zone has none of (CR 109.2), never the object as it is later - Haunted Screen puts its counters on
/// a noncreature artifact and only then becomes a creature. The creature is under this ability's controller's control. The
/// number put, as many as the replacement effects left (CR 614.1), is `data[0]` and the creature's id `data[1]`. The core
/// announces the +1/+1 counters one player puts on one creature at once as one event; `.sums_per_subject()` makes it one
/// trigger per creature per batch whoever put them, the numbers added up (CR 603.2c: counters put on two creatures at once
/// trigger it twice). The `listens` mask is `EventMask::COUNTERS`. Simic Ascendancy, Shalai and Hallar and Moss-Pit Skeleton
/// print it; Wildwood Scourge narrows it to another non-Hydra creature.
pub fn plus_one_counters_put_on_a_creature_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::PlusOne, amount, types, .. }
            if *amount > 0 && types.has(CardType::Creature) && q.controller(*object) == me.controller =>
        {
            Some(Fired { subject: Target::Object(*object), data: [*amount as u32, object.0] })
        }
        _ => None,
    }
}

/// "Whenever you put one or more +1/+1 counters on a creature" (CR 122.6, 603.2c): the player who put them is the event's, so
/// counters an opponent's spell or ability puts on a creature do not trigger it, while ones its controller puts on any creature
/// (theirs or another player's, one entering with them included) do - a creature immediately after they were put, as
/// `plus_one_counters_put_on_a_creature_you_control` reads it (CR 603.10). The creature is the subject, the number put is
/// `data[0]` and the creature's id `data[1]`; one player's counters on one creature at once are one event, so it triggers
/// once per creature however its counters were put. The `listens` mask is `EventMask::COUNTERS`. Earth Kingdom General prints
/// it, and `you_put_plus_one_counters_on_a_creature_you_control` narrows it to creatures its controller controls.
pub fn you_put_plus_one_counters_on_a_creature(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::PlusOne, amount, by, types, .. }
            if *amount > 0 && *by == me.controller && types.has(CardType::Creature) =>
        {
            Some(Fired { subject: Target::Object(*object), data: [*amount as u32, object.0] })
        }
        _ => None,
    }
}

/// "Whenever you put one or more +1/+1 counters on a creature you control" (CR 122.6, 122.6a, 603.2c): the wider trigger, narrowed
/// to a creature entering or already under your control. Stocking the Pantry and Terrasymbiosis print it (and Casey Jones, Back
/// Alley Brute).
pub fn you_put_plus_one_counters_on_a_creature_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_put_plus_one_counters_on_a_creature(q, me, event).filter(|fired| fired.subject.object().is_some_and(|c| q.controller(c) == me.controller))
}

/// "Whenever you put one or more -1/-1 counters on a creature" (CR 122.6, 603.2c): put by you, on anyone's creature, each creature
/// its own event, whatever put them there: an effect, a cost, damage from a source with wither or infect, or a creature entering
/// with them. It is judged as the creature was just after they were put (CR 603.10), so one they kill counts. The creature is the
/// subject, the number put ("that many") `data[0]`. Nest of Scarabs, Hapatra, Vizier of Poisons and Obelisk Spider print it.
pub fn you_put_minus_one_counters_on_a_creature(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::MinusOne, amount, by, types, .. }
            if *amount > 0 && *by == me.controller && types.has(CardType::Creature) =>
        {
            Some(Fired { subject: Target::Object(*object), data: [*amount as u32, object.0] })
        }
        _ => None,
    }
}

/// `you_put_minus_one_counters_on_a_creature` as a trigger condition.
pub const YOU_PUT_MINUS_ONE_COUNTERS_ON_A_CREATURE: Trigger = when_asked(EventMask::COUNTERS, you_put_minus_one_counters_on_a_creature);

/// "Whenever you cast a spell with {X} in its mana cost" (CR 107.3, 601.2i, 603.2): the spell's mana cost as it is on the
/// stack, whatever X is chosen to be; a copy is not cast (CR 707.10). The trigger is about the spell (its subject), and
/// carries no X: an ability that needs it reads the spell's X as the ability resolves (on the stack, or as it last was there
/// once it has left, CR 608.2h), since X can change while the ability waits. The `listens` mask is `EventMask::SPELL_CAST`.
/// Matterbending Mage and Geometer's Arthropod print it.
pub fn you_cast_a_spell_with_x_in_its_mana_cost(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.mana_cost(*spell).x > 0 => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// Cascade's effect (CR 702.85a): exile cards from the top of the library until a nonland card with a lesser mana value than
/// the spell's; its controller may cast it without paying its mana cost; then every card exiled and not cast goes to the
/// bottom of the library in a random order. Between the two, "as you cascade, you may put a land card from among the exiled
/// cards onto the battlefield tapped" (Averna, the Chaos Bloom, `Game::cascade_land_sources`) is asked, once for each ability
/// that says it, whether or not a card that may be cast was found (her rulings). The spell's mana value is its card's, X
/// included, as it is now or as it last was (CR 608.2h). Judged by the card rather than the face cast (an Adventure's cheaper
/// face is not considered).
fn cascade_resolves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let def = g.card(g.chars(item.object).card);
    let limit = def.cost.mana_value() + def.cost.x as u32 * g.obj(item.object).x as u32;

    let (exiled, hit) = crate::library::exile_until_nonland(g, player, None, &|q, card| q.card(q.chars(card).card).cost.mana_value() < limit);
    for source in g.cascade_land_sources(player) {
        let mut lands = crate::library::still_exiled(g, &exiled);
        lands.retain(|&card| g.chars(card).is(CardType::Land));
        let chosen = crate::choose::cards_from(g, player, source, Purpose::PutOntoBattlefield, lands.clone(), lands, 1, true)?;
        if let Some(&land) = chosen.first() {
            g.put_onto_battlefield_by(land, player, true, player)?;
        }
    }
    // "You may cast it without paying its mana cost if the resulting spell's mana value is less than this spell's": the face
    // cast is the spell, so only a face under the limit may be (CR 702.85a, 709.3b, 716.3b).
    if let Some(card) = hit {
        let ways: Vec<CastWay> = g.cast_ways_during_resolution(card).into_iter().filter(|w| u32::from(w.mana_value) < limit).collect();
        if !ways.is_empty() && matches!(g.ask(player, RequestKind::May { source: card, purpose: Purpose::CastOrBottom })?, Answer::Yes)
            && let Some(way) = crate::choose::cast_way(g, player, card, ways)?
        {
            g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), way: Some(way.way), ..CastTerms::default() })?;
        }
    }

    // What was cast has left exile with its identity; the rest go to the bottom, shuffled among themselves.
    let rest = crate::library::still_exiled(g, &exiled);
    g.put_into_library(&rest, LibraryPlace::BottomInRandomOrder);
    Ok(())
}

/// Annihilator N (CR 702.86a): "Whenever this creature attacks, defending player sacrifices N permanents." The defending
/// player is the one attacked, or the controller of the planeswalker or protector of the battle attacked (CR 508.5).
/// Emrakul, the Aeons Torn and Ulamog's Crusher print it.
pub const fn annihilator<const N: u8>(text: &'static str) -> AbilityDef {
    triggered(ANNIHILATOR, annihilate::<N>, text)
}

/// Whether `player` has the most life or is tied for most life (CR 702.105a): `player` is still in the game and no player
/// still in the game has more (CR 800.4: the game goes on without a player who has left, who is no longer "the player with
/// the most life", whatever their last life total, and does not count against another). Preacher of the Schism's two abilities, dethrone and Scourge of the
/// Throne's intervening "if" (asked again as it resolves, CR 603.4, after the attacked player may have left) ask it.
pub fn has_most_life(q: &dyn Query, player: PlayerId) -> bool {
    let state = q.state();
    state.in_game(player) && state.apnap().all(|other| state.player(other).life <= state.player(player).life)
}

/// "Whenever this creature attacks the player with the most life or tied for most life" (CR 508.1m, 702.105a): it attacks a
/// player, never a planeswalker or battle (the rulings), and that player has the most life as the attack is declared; once
/// the ability has triggered, life totals no longer matter. Dethrone and Preacher of the Schism print it. The `listens` mask is
/// `EventMask::ATTACKS`.
pub fn this_attacks_the_player_with_the_most_life(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if *attacker == me.source && has_most_life(q, *p) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this creature attacks" (CR 508.1m, 603.2): its own attack, whatever it attacks. Aragorn, King of Gondor and
/// Caustic Bronco print it. The `listens` mask is `EventMask::ATTACKS`.
pub fn this_attacks(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Pack tactics \u{2014} Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this
/// combat" (CR 508.1, 603.4, 207.2c): the power each attacker has as it is declared, read once, as it attacks. What a player
/// attacked with doesn't change, so the "if" is asked here and not again as the ability resolves. Intrepid Outlander and Battle
/// Cry Goblin print it.
pub fn this_attacks_having_attacked_with_total_power_six(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let total: i32 = q.state().attackers.iter().map(|a| q.chars(a.id).power.map_or(0, i32::from)).sum();
    if total >= 6 { this_attacks(q, me.source, event) } else { None }
}

/// "Whenever a creature you control with flying attacks" (CR 508.1m, 603.2): each creature declared as an attacker that the
/// source's controller controls and that has flying as the attack is declared, about that creature. With `once_per_batch` it is
/// "whenever one or more creatures you control with flying attack" (CR 603.2c). Shadow Puppeteers prints the first, Teo, Spirited
/// Glider the second.
pub fn creature_you_control_with_flying_attacks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == q.controller(source) && q.chars(*attacker).keywords.has(Keyword::Flying) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Whenever this permanent becomes the target of a spell an opponent controls" (CR 115.1, 603.2c): a spell only, not an ability
/// (`Event::BecameTarget` with `ability` clear), and only one an opponent of this permanent's controller controls. Opaline
/// Sliver grants it, and Tectonic Giant prints it beside its attack.
pub fn this_targeted_by_an_opponents_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, ability: false, .. }
            if *t == source && q.state().opponents(q.controller(source)).any(|p| p == *controller) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever this creature attacks" with the attacking creature as the trigger's subject, for an ability that refers to the
/// attacker - a target it names "creature defending player controls" (CR 508.5), which a target filter reads through
/// `Query::event_subject`, or text that says "it". The plain `this_attacks` carries no subject, and an ability whose every
/// target is illegal is removed as it would be put on the stack (CR 603.3d), so the ability needs this one. Giant Space Amoeba,
/// Spring Splasher and Warkite Marauder print it.
pub fn this_attacks_subject(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker == source => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "Whenever this creature attacks while saddled" (CR 702.171b, 508.1m, 603.2): its own attack, declared while it is saddled
/// (until end of turn, CR 702.171b); a Mount that is saddled afterwards, or was saddled and has left the battlefield and come back
/// (CR 400.7), does not trigger it. Brightfield Glider, Brightfield Mustang, Bulwark Ox, Gloryheath Lynx and Guardian Sunmare
/// print it. The `listens` mask is `EventMask::ATTACKS`.
pub fn this_attacks_while_saddled(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker == source && q.is_saddled(source) => Fired::PLAIN,
        _ => None,
    }
}

pub const THIS_ATTACKS_WHILE_SADDLED: Trigger = when(EventMask::ATTACKS, this_attacks_while_saddled);

/// "Whenever this creature is dealt damage" (CR 120.2, 603.2c): the damage it is dealt at once, even if it is lethal, the
/// creature the subject, `.damage_amount()` for "that much"; what several sources deal it at once - the blockers of one
/// combat - is one trigger for the total (`when_dealt_damage`, the enrage ruling). Screaming Nemesis and Hexhaven
/// Invigorator print it.
pub const THIS_DEALT_DAMAGE: Trigger = when_dealt_damage(to_this);

fn to_this(_: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    dealt.target == Target::Object(me.source)
}

/// "Whenever this creature is dealt combat damage, you gain that much life" (CR 120.2a, 510.2): fires only on combat damage dealt
/// to this creature, which is the subject; `.damage_amount()` gives "that much". Pious Warrior and Wall of Essence print it.
/// Noncombat damage does not count.
pub const THIS_DEALT_COMBAT_DAMAGE: Trigger = when_dealt_damage(to_this_in_combat);

fn to_this_in_combat(_: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    dealt.combat && dealt.target == Target::Object(me.source)
}

/// "Whenever a source deals damage to this [permanent]" (CR 120.2, 603.2): any source, creature or not, whoever controls it,
/// and the source is the trigger's subject (`Target::Object`) for "that source's controller"; damage of zero is not dealt. Rona,
/// Tolarian Obliterator, Phyrexian Obliterator and Reaper of Sheoldred print it. The `listens` mask is `EventMask::DAMAGE`.
pub fn a_source_deals_damage_to_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target: Target::Object(hurt), amount, .. } if *hurt == source && *amount > 0 => Fired::about(Target::Object(*dealer)),
        _ => None,
    }
}

/// "Whenever you're dealt damage" (CR 120.8, 603.2c): damage dealt to the ability's controller, the player the subject,
/// `.damage_amount()` for "that much"; what several sources deal them at once is one trigger for the total
/// (`when_dealt_damage`). Lich and Living Artifact print it.
pub const YOU_ARE_DEALT_DAMAGE: Trigger = when_dealt_damage(to_you);

fn to_you(_: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    dealt.target == Target::Player(me.controller)
}

/// "Whenever you're dealt combat damage" (CR 120.2, 510.2, 603.2c): combat damage dealt to the ability's controller, the player the
/// subject; what several creatures deal at once is one trigger (`when_dealt_damage`). Noncombat damage does not count. Swarmborn
/// Giant and Contested Game Ball print it.
pub const YOU_ARE_DEALT_COMBAT_DAMAGE: Trigger = when_dealt_damage(to_you_in_combat);

fn to_you_in_combat(_: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    dealt.combat && dealt.target == Target::Player(me.controller)
}

/// "Whenever a creature is dealt damage" (CR 120.2, 603.2c): any creature, whoever controls it, and the damage it is dealt at once,
/// even if it is lethal; the creature is the subject, `.damage_amount()` for "that many" (`when_dealt_damage`). Expedited Inheritance
/// and Death Pits of Rath print it.
pub const A_CREATURE_IS_DEALT_DAMAGE: Trigger = when_dealt_damage(to_a_creature);

fn to_a_creature(q: &dyn Query, _: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(hurt) if q.chars(hurt).is(CardType::Creature))
}

/// "Whenever an opponent is dealt noncombat damage" (CR 120.2, 603.2c): damage that is not combat damage, from any source,
/// whoever controls it, to an opponent of the ability's controller as a player, who is the trigger's subject. What several sources
/// deal one opponent at once is one trigger; two opponents dealt damage at once are two (`when_dealt_damage`), unless the text says
/// "one or more opponents" and the ability is `once_per_batch`. "A source you control deals" it is another event, one for each source
/// (`source_you_control_deals_noncombat_damage_to_an_opponent`). Chandra's Spitfire and Massacre Girl, Most Wanted print it, and
/// Master of Barbs with "one or more opponents".
pub const AN_OPPONENT_IS_DEALT_NONCOMBAT_DAMAGE: Trigger = when_dealt_damage(noncombat_to_an_opponent);

fn noncombat_to_an_opponent(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    !dealt.combat && matches!(dealt.target, Target::Player(player) if q.state().opponents(me.controller).any(|o| o == player))
}

/// "Whenever a creature you control deals combat damage" (CR 510.2, 603.2), to anything, and of more than zero (damage prevented to
/// nothing is not dealt). The creature is the subject, and `CREATURE_YOU_CONTROL_DEALS_COMBAT_DAMAGE` makes one trigger of all a creature
/// deals at once (CR 603.2c). Noble Purpose and Five-Alarm Fire print it, and Quest for the Gemblades adds "to a creature". The `listens` mask is
/// `EventMask::DAMAGE`.
pub fn creature_you_control_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.controller(*source) == me.controller && q.chars(*source).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

/// "Whenever a source you control deals damage to an opponent" (CR 120.3, 603.2), combat damage or not: otherwise as
/// `source_you_control_deals_noncombat_damage_to_an_opponent`, which is this with less. Quest for Pure Flame prints it. The `listens`
/// mask is `EventMask::DAMAGE`.
pub fn source_you_control_deals_damage_to_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { target: Target::Player(p), amount, controller, .. }
            if *amount > 0 && *controller == me.controller && q.state().opponents(me.controller).any(|o| o == *p) =>
        {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

/// "Whenever a source you control deals noncombat damage to an opponent" (CR 120.3, 603.2): any source its controller controls as it
/// dealt the damage (a spell, an ability's source or a permanent, even one that has since left; `Event::Damage::controller`), to an
/// opponent as a player and not a permanent they control, and of more than zero (damage prevented to nothing is not dealt). Each
/// source's damage is its own trigger (CR 603.2c), and `damage_amount` keeps that source's amount for "that many". The opponent is the
/// trigger's subject ("that player"). Niv-Mizzet, Visionary, Virtue of Courage, Fear of Burning Alive and Chandra's
/// Pyreling print it. The `listens` mask is `EventMask::DAMAGE`.
pub fn source_you_control_deals_noncombat_damage_to_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { kind, .. } if !kind.is_combat() => source_you_control_deals_damage_to_an_opponent(q, me, event),
        _ => None,
    }
}

/// "Whenever you sacrifice an artifact" (CR 701.21a, 603.10a): an artifact of yours that a sacrifice moved from the battlefield,
/// read as it was when it left, so a Lander or a Treasure sacrificed as a cost counts. Its trigger event is the sacrifice, which
/// the engine tells from it (`Triggering::on_sacrifice`). Biotech Specialist and Gleaming Geardrake print it.
pub fn you_sacrifice_an_artifact(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = sacrificed_by(q, me.controller, event)?;
    if q.chars(sacrificed).is(CardType::Artifact) { Fired::PLAIN } else { None }
}

pub const YOU_SACRIFICE_AN_ARTIFACT: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_an_artifact);

/// "Whenever you sacrifice a Clue or Food" (CR 701.21a, 603.10a): a permanent of yours that a sacrifice moved from the battlefield,
/// read as it was when it left; one that was both a Clue and a Food triggers once. One trigger for each permanent, however many are
/// sacrificed together (CR 603.2c). Jenny Flint and Astrid Peth print it.
pub fn you_sacrifice_a_clue_or_food(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_sacrifice_a_subtype::<{ crate::lands::sub(Subtype::Clue) }>(q, me, event)
        .or_else(|| you_sacrifice_a_subtype::<{ crate::lands::sub(Subtype::Food) }>(q, me, event))
}

pub const YOU_SACRIFICE_A_CLUE_OR_FOOD: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_clue_or_food);

/// "Whenever you sacrifice a land" (CR 701.21a, 603.10a): a land of yours that a sacrifice moved from the battlefield, read as it
/// was when it left (a land that was also a creature or an artifact still counts), so a land sacrificed as a cost counts. One
/// trigger for each land, however many are sacrificed together (CR 603.2c). Baloth Prime and Hearthhull, the Worldseed print it.
pub fn you_sacrifice_a_land(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = sacrificed_by(q, me.controller, event)?;
    if q.chars(sacrificed).is(CardType::Land) { Fired::PLAIN } else { None }
}

pub const YOU_SACRIFICE_A_LAND: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_land);

/// "Whenever you sacrifice a creature" (CR 701.21a, 603.10a): a creature of yours that a sacrifice moved from the battlefield, read as
/// it was when it left (CR 603.10a), so a creature that was also a land or an artifact counts. One trigger for each creature, however
/// many are sacrificed together (CR 603.2c). Ruthless Deathfang, Kels, Fight Fixer and Tresserhorn's Lord, Returned print it.
pub fn you_sacrifice_a_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = sacrificed_by(q, me.controller, event)?;
    if q.chars(sacrificed).is(CardType::Creature) { Fired::PLAIN } else { None }
}

pub const YOU_SACRIFICE_A_CREATURE: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_creature);

/// "Whenever you sacrifice a permanent" (CR 701.21a, 603.10a): any permanent of yours that moved from the battlefield by a sacrifice, the
/// source itself included, read as it was when it left. One trigger for each permanent, however many are sacrificed together.
/// Popular Egotist prints it.
pub fn you_sacrifice_a_permanent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    sacrificed_by(q, me.controller, event)?;
    Fired::PLAIN
}

pub const YOU_SACRIFICE_A_PERMANENT: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_permanent);

/// "Whenever you sacrifice a token" (CR 701.21a, 603.10a): a token of yours that a sacrifice moved from the battlefield, read as it
/// was when it left, so a Treasure sacrificed as a cost counts. One trigger for each token, however many are sacrificed together
/// (CR 603.2c). Burdened Aerialist and The Sackville-Bagginses print it.
pub fn you_sacrifice_a_token(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = sacrificed_by(q, me.controller, event)?;
    if q.obj(sacrificed).token { Fired::PLAIN } else { None }
}

pub const YOU_SACRIFICE_A_TOKEN: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_token);

/// "Whenever you sacrifice another permanent" (CR 701.21a, 603.10a): `you_sacrifice_a_permanent` without the source itself, which
/// sacrificed alongside others still sees them. Pirate Peddlers and Vito, Fanatic of Aclazotz print it.
pub fn you_sacrifice_another_permanent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = sacrificed_by(q, me.controller, event)?;
    if sacrificed == me.source { None } else { Fired::PLAIN }
}

pub const YOU_SACRIFICE_ANOTHER_PERMANENT: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_another_permanent);

/// "Whenever you sacrifice another creature" (CR 701.21a, 603.10a): a creature of yours other than the source that a sacrifice moved
/// from the battlefield, read as it was when it left, so one sacrificed as a cost counts and so does a token. One trigger for each
/// creature, about it, with its mana value in `data[0]`. Rakdos, the Muscle and Ashad, the Lone Cyberman print it.
pub fn you_sacrifice_another_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = sacrificed_by(q, me.controller, event)?;
    if sacrificed == me.source || !q.chars(sacrificed).is(CardType::Creature) {
        return None;
    }
    Some(Fired { subject: Target::Object(sacrificed), data: [q.mana_value(sacrificed), 0] })
}

pub const YOU_SACRIFICE_ANOTHER_CREATURE: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_another_creature);

/// "Whenever a player sacrifices a permanent" (CR 701.21a, 603.10a): a permanent that a sacrifice moved from the battlefield under
/// any player's control, the source itself included (CR 603.10a). One trigger for each permanent, however many are sacrificed
/// together (CR 603.2c). Mayhem Devil, Merchant of Venom and Carmen, Cruel Skymarcher print it.
pub fn a_player_sacrifices_a_permanent(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    sacrificed(event).and(Fired::PLAIN)
}

pub const A_PLAYER_SACRIFICES_A_PERMANENT: Trigger = when_asked(EventMask::ZONE_CHANGE, a_player_sacrifices_a_permanent);

/// "Whenever a player sacrifices a creature" (CR 701.21a, 603.10a): a creature that a sacrifice moved from the battlefield under any
/// player's control, read as it was when it left (CR 603.10a), so a creature that was also a land or an artifact counts. One trigger
/// for each creature, however many are sacrificed together (CR 603.2c). Mortician Beetle, Thraximundar and Evin, Waterdeep Opportunist
/// print it.
pub fn a_player_sacrifices_a_creature(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = sacrificed(event)?;
    if q.chars(sacrificed).is(CardType::Creature) { Fired::PLAIN } else { None }
}

pub const A_PLAYER_SACRIFICES_A_CREATURE: Trigger = when_asked(EventMask::ZONE_CHANGE, a_player_sacrifices_a_creature);

/// "Whenever you sacrifice [a permanent]" (CR 701.21a): the permanent `player` sacrificed, as it last was on the
/// battlefield, for the card to judge the quality it names. The ability looks back as any ability that triggers on a sacrifice
/// does (CR 603.10a), and its trigger event is the sacrifice, not the dying: the engine tells both from the event and the
/// condition (`CardTable::looks_back`, `Triggering::on_sacrifice`). Tireless Tracker (a Clue) and Biotech Specialist (an
/// artifact) print it.
pub fn sacrificed_by(q: &dyn Query, player: PlayerId, event: &Event) -> Option<ObjectId> {
    sacrificed(event).filter(|&old| q.controller(old) == player)
}

/// The permanent a sacrifice (CR 701.21a) moved from the battlefield, whoever controlled it: what `sacrificed_by` and
/// `history::sacrificed_this_turn` (which asks the controller of the last-known row, for a static's condition) build on.
pub fn sacrificed(event: &Event) -> Option<ObjectId> {
    match event {
        Event::ZoneChange { old, from, reason: ZoneReason::Sacrifice, .. } if from.is(ZoneKind::Battlefield) => Some(*old),
        _ => None,
    }
}

/// "Whenever an opponent sacrifices [a permanent of a type]" (CR 701.21a, 603.10a): a permanent of the card type `kind` that a
/// sacrifice moved from the battlefield under an opponent's control, read as it was when it left, so one sacrificed as a cost
/// counts. One trigger for each permanent, however many are sacrificed together (CR 603.2c). The trigger is about that opponent
/// ("them"), who is not a target. Vengeful Tracker (an artifact) prints it, and `AN_OPPONENT_SACRIFICES_A_CREATURE` is it of a creature.
pub fn an_opponent_sacrifices(q: &dyn Query, me: &Asker, event: &Event, kind: CardType) -> Option<Fired> {
    let old = sacrificed(event).filter(|&old| q.chars(old).is(kind))?;
    let who = q.controller(old);
    if q.state().opponents(me.controller).any(|opponent| opponent == who) { Fired::about(Target::Player(who)) } else { None }
}

/// "Whenever an opponent sacrifices a creature" (`an_opponent_sacrifices`). Legate Lanius, Caesar's Ace and Malik, Grim
/// Manipulator print it.
pub const AN_OPPONENT_SACRIFICES_A_CREATURE: Trigger =
    when_asked(EventMask::ZONE_CHANGE, |q, me, event| an_opponent_sacrifices(q, me, event, CardType::Creature));

/// "Whenever an opponent sacrifices a nontoken permanent" (CR 701.21a, 603.10a, 111.7): the nontoken permanent an opponent of the
/// trigger's controller sacrificed, read as it was when it left, so one sacrificed as a cost counts. Its subject is that permanent,
/// and `data[0]` is the opponent who sacrificed it, so the effect can ask that player. The card it became is put with
/// `effects::return_what_it_became_under`.
/// A token is no card to put anywhere (CR 111.7). It That Betrays and Nazgûl Battle-Mace print it.
pub fn an_opponent_sacrifices_a_nontoken_permanent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = sacrificed(event).filter(|&old| !q.obj(old).token)?;
    let who = q.controller(old);
    if q.state().opponents(me.controller).any(|opponent| opponent == who) {
        Some(Fired { subject: Target::Object(old), data: [who.0 as u32, 0] })
    } else {
        None
    }
}

/// "Whenever you create [a token]" (CR 701.7a, 111.2): the token `player` created, for the card to judge the quality it names.
/// The player who creates a token is its owner (CR 111.2). A creation, not an entry: a copy of a permanent spell that becomes a
/// token as it resolves was not created (CR 111.13). Each token created is its own event, however many are created together
/// (CR 603.2c); with `.once_per_batch()` it is "one or more". Staff of the Storyteller (a creature token) and Mirkwood Bats (any
/// token) print it.
pub fn created_by(q: &dyn Query, player: PlayerId, event: &Event) -> Option<ObjectId> {
    match event {
        Event::ZoneChange { new, reason: ZoneReason::Created, .. } if q.obj(*new).owner == player => Some(*new),
        _ => None,
    }
}

/// "Whenever you sacrifice a [subtype]" (CR 701.21a, 205.3): a permanent of yours with the subtype that a sacrifice moved from the
/// battlefield, as it last was there, the subtype a word of the text of the source (CR 612.2) and `SUBTYPE` a `Subtype` as `u16`
/// (`lands::sub`). With `.once_per_batch()` it is "one or more". Camellia, the Seedmiser prints it
/// for Foods (and Tireless Tracker for Clues).
pub fn you_sacrifice_a_subtype<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = sacrificed_by(q, me.controller, event)?;
    let subtype = q.words(me.source).subtype(crate::lands::printed(SUBTYPE));
    if q.chars(sacrificed).has_subtype(subtype) { Fired::PLAIN } else { None }
}

/// "Whenever this creature attacks or blocks" (CR 508.1m, 509.1, 603.2): its own attack or its own block of any
/// attacker. Smuggler's Copter and Bebop & Rocksteady print it.
pub fn this_attacks_or_blocks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker == source => Fired::PLAIN,
        _ => this_blocks(q, source, event).and(Fired::PLAIN),
    }
}

/// "Whenever enchanted creature attacks or blocks" (CR 508.1m, 509.1, 603.2): the creature this Aura is attached to is declared
/// as an attacker, or as a blocker. The creature is the trigger's subject, which "it" is. Imprison and Super Soldier Serum print it.
pub fn enchanted_creature_attacks_or_blocks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker: creature, .. } | Event::Blocks { blocker: creature, declared: true, .. }
            if q.attached_to(source) == Some(*creature) =>
        {
            Fired::about(Target::Object(*creature))
        }
        _ => None,
    }
}

/// "Whenever this creature blocks" (CR 509.1, 509.3a, 603.2): its own block, once however many attackers it blocks (the attacker
/// it was declared to block), itself the subject. Chub Toad ("blocks or becomes blocked") and Goblin Snowman print it.
pub fn this_blocks(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, declared: true, .. } if *blocker == source => Fired::about(Target::Object(source)),
        _ => None,
    }
}

/// "Whenever a creature blocks" (CR 509.1, 509.3a, 603.2): any creature's block, once per blocking creature, whoever controls it. The
/// blocker is the subject, so a `ping_subject_controller` effect reaches its controller. Heat of Battle and Battle Strain print it,
/// Powerstone Minefield as "attacks or blocks" and Battle Cry as "blocks this turn".
pub fn a_creature_blocks(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, declared: true, .. } => Fired::about(Target::Object(*blocker)),
        _ => None,
    }
}

/// "Whenever this creature blocks or becomes blocked" (CR 509.3a, 509.3c): it blocks (`this_blocks`), or it becomes blocked (CR
/// 509.1h, the transition once, however many creatures block it, or an effect makes it blocked). Use with
/// `when_asked(EventMask(EventMask::BLOCKS.0 | EventMask::BECAME_BLOCKED.0), ..)`. Chub Toad and Spitting Slug print it.
pub fn this_blocks_or_becomes_blocked(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::BecameBlocked { attacker } if attacker == asker.source => Fired::PLAIN,
        _ => this_blocks(q, asker.source, event),
    }
}

/// "Whenever this creature deals damage to a player" (CR 603.2, 120.2, 120.8): damage of more than 0 dealt by `source` to a
/// player, that player the subject (not the trigger's controller). Abyssal Specter, Pit Scorpion and Serpent Generator's Snake
/// print it.
pub fn this_deals_damage_to_a_player(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(player), amount, .. } if *from == source && *amount > 0 => {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

/// "Whenever this creature deals damage" (CR 603.2, 120.2, 120.8), to anything and in combat or not: damage of more than 0 dealt by
/// `source`, how much in the trigger's data. Made a trigger by `THIS_DEALS_DAMAGE`, which triggers once for all the damage dealt at the
/// same time (CR 510.2); `sums_at_least(n)` is added for "deals n or more damage". Cecil, Dark Knight, The Foretold Soldier and Spinneret and
/// Spiderling (4 or more) print it.
pub fn this_deals_damage(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, amount, .. } if *from == source && *amount > 0 => Some(Fired { subject: Target::None, data: [*amount as u32, 0] }),
        _ => None,
    }
}

/// "Whenever this creature deals damage to an opponent" (CR 603.2, 120.2): damage of more than 0 dealt by `asker.source` to one of its
/// controller's opponents, the player the subject. Hypnotic Specter and Nicol Bolas print it.
pub fn this_deals_damage_to_opponent(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    if let Event::Damage { source, target: Target::Player(player), amount, .. } = event
        && *source == asker.source && *amount > 0
        && q.state().opponents(asker.controller).any(|p| p == *player)
    {
        return Fired::about(Target::Player(*player));
    }
    None
}

/// "Whenever this creature deals damage to a creature" (CR 603.2, 120.2), in combat or not, whoever controls that creature: damage
/// of more than 0 dealt by `asker.source` to a creature, the creature the subject. Each creature dealt damage is a trigger of its
/// own. Bellowing Fiend and Flesh Reaver ("a creature or opponent", with `this_deals_damage_to_opponent`) print it.
pub fn this_deals_damage_to_a_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Object(creature), amount, .. }
            if *source == asker.source && *amount > 0 && q.chars(*creature).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*creature))
        }
        _ => None,
    }
}

/// "Whenever enchanted creature deals damage to an opponent" (CR 603.2, 120.2, 303.4): damage, combat or not, dealt by the creature
/// the Aura `asker.source` is attached to, to a player who is an opponent of the Aura's controller - not of the creature's
/// (the rulings, CR 109.5). Each such event is one trigger, however much damage; zero damage is no event (CR 120.8, the core).
/// The player is the subject. Curiosity and Ophidian Eye print it (Keen Sense too).
pub fn enchanted_creature_deals_damage_to_an_opponent(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    if let Event::Damage { source, target: Target::Player(player), .. } = event
        && q.attached_to(asker.source) == Some(*source)
        && q.state().opponents(asker.controller).any(|p| p == *player)
    {
        return Fired::about(Target::Player(*player));
    }
    None
}

/// "Whenever this creature blocks or becomes blocked by a creature" (CR 603.2, 509.3b): the other creature in the block is the
/// subject (`other_creature_in_block_with_this`). Aisling Leprechaun and Lim-Dul's Cohort print it as it stands.
pub fn blocks_or_becomes_blocked(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = other_creature_in_block_with_this(q, asker.source, event)?;
    Fired::about(Target::Object(other))
}

/// "Whenever this creature blocks or becomes blocked by a nonblack creature" (CR 509.3b, 509.3d, 603.2): `other_creature_in_block_with_this`
/// when that creature is not black, the colour read through the words of the source's text (CR 612), about it. Deathgazer, Dread
/// Specter and Gorgon Recluse print it.
pub fn blocks_or_becomes_blocked_by_nonblack_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = other_creature_in_block_with_this(q, asker.source, event)?;
    if q.chars(other).colors.has(q.words(asker.source).color(Color::Black)) {
        return None;
    }
    Fired::about(Target::Object(other))
}

/// "The other creature in a block involving this one" (CR 509.1, 509.3b, 603.2): when `source` blocks a creature or is blocked
/// by one, that creature, still a creature as the block happens. Aisling Leprechaun, Cockatrice and Abomination ("whenever this
/// creature blocks or becomes blocked by ...") print it; each adds its own condition on the other creature.
pub fn other_creature_in_block_with_this(q: &dyn Query, source: ObjectId, event: &Event) -> Option<ObjectId> {
    let (blocker, attacker) = event.becomes_blocked_by()?;
    let other = if attacker == source {
        blocker
    } else if blocker == source && matches!(event, Event::Blocks { .. }) {
        // One that entered blocking is blocking and never "blocked" (CR 509.4).
        attacker
    } else {
        return None;
    };
    q.chars(other).is(CardType::Creature).then_some(other)
}

/// "Whenever [`creature`] blocks one or more [...] creatures" (CR 509.3e), `such` the quality, asked of each as it is blocked (CR
/// 509.3f): it blocks such a creature, having blocked none since it became a blocking creature. So an effect that gives it another
/// attacker to block triggers it only for the first such one, and one that removes it from combat and makes it block again triggers it
/// again (the rulings of Balduvian Warlord, 2006-07-15, and Sorrow's Path, 2009-10-01). Used with `once_per_batch`: blocks made together
/// are one (CR 603.2c). Rashka the Slayer prints it, and `blocks_or_becomes_blocked_by_one_or_more` is half of it.
pub fn blocks_one_or_more(q: &dyn Query, creature: ObjectId, event: &Event, such: impl Fn(&Chars) -> bool) -> Option<Fired> {
    let Event::Blocks { blocker, attacker, declared, .. } = *event else { return None };
    if blocker != creature {
        return None;
    }
    let blocks = if declared {
        // Every creature it began to block with this, whatever it blocked before it was removed from combat.
        q.creatures_blocked_by(creature).into_iter().any(|a| is_such_a_creature(&q.chars(a), &such))
    } else {
        is_such_a_creature(&q.chars(attacker), &such) && {
            let combat = crate::history::this_combat(q);
            let began = combat.iter().rposition(|r| matches!(r.event, Event::Blocks { blocker: b, declared: true, .. } if b == creature));
            !combat[began.unwrap_or(0)..].iter().any(|r| match r.event {
                Event::Blocks { blocker: b, attacker_was, .. } => b == creature && is_such_a_creature(&attacker_was.chars(q), &such),
                _ => false,
            })
        }
    };
    if blocks { Fired::about(Target::Object(creature)) } else { None }
}

/// "Whenever [`creature`] blocks or becomes blocked by one or more [...] creatures" (CR 509.3e), `such` the quality, a word of it read
/// through the source's text (CR 612): `blocks_one_or_more`, or it becomes blocked by such a creature, declared as a blocker, made to
/// block it or put onto the battlefield blocking it (CR 509.3d), when none has blocked it since it became a blocked creature. One
/// that blocks it after others without the quality triggers it (CR 509.3e, 509.3f); one more, or one that comes once the first has gone,
/// does not (Amphibious Kavu's ruling, 2004-10-04: once per combat). An attacker that an effect made unblocked and that is blocked again
/// becomes blocked anew (CR 509.3c). About the creature itself. Used with `when_asked(EventMask::BLOCKS, ..)` and `once_per_batch`
/// (CR 603.2c). Serra Inquisitors, Amphibious Kavu, Dwarven Soldier and Godsend (the equipped creature, any creature) print it.
pub fn blocks_or_becomes_blocked_by_one_or_more(q: &dyn Query, creature: ObjectId, event: &Event, such: impl Fn(&Chars) -> bool) -> Option<Fired> {
    let becomes_blocked = match *event {
        // Every creature blocking it began to with this, however many have blocked it before it became unblocked.
        Event::BecameBlocked { attacker } => attacker == creature && q.creatures_blocking(creature).into_iter().any(|b| is_such_a_creature(&q.chars(b), &such)),
        _ => {
            event.becomes_blocked_by().is_some_and(|(blocker, attacker)| attacker == creature && is_such_a_creature(&q.chars(blocker), &such)) && {
                let combat = crate::history::this_combat(q);
                // The block that made it a blocked creature is the record just before `BecameBlocked`.
                let began = combat.iter().rposition(|r| r.event == Event::BecameBlocked { attacker: creature });
                !combat[began.map_or(0, |at| at.saturating_sub(1))..].iter().any(|r| match r.event {
                    Event::Blocks { attacker, blocker_was, .. } | Event::EnteredBlocking { attacker, blocker_was, .. } => {
                        attacker == creature && is_such_a_creature(&blocker_was.chars(q), &such)
                    }
                    _ => false,
                })
            }
        }
    };
    if becomes_blocked { Fired::about(Target::Object(creature)) } else { blocks_one_or_more(q, creature, event, such) }
}

fn is_such_a_creature(chars: &Chars, such: &impl Fn(&Chars) -> bool) -> bool {
    chars.is(CardType::Creature) && such(chars)
}

/// "Whenever this creature blocks or becomes blocked by a non-Wall creature" (CR 509.1, 509.3b, 603.2) as a `when_asked`
/// condition with `EventMask::BLOCKS`: `other_creature_in_block_with_this` when that creature is not a Wall, the type read
/// through the words of the source's text (CR 612), about it. Cockatrice and Thicket Basilisk print it.
pub fn blocks_or_becomes_blocked_by_non_wall(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = other_creature_in_block_with_this(q, asker.source, event)?;
    if q.chars(other).has_subtype(q.words(asker.source).subtype(Subtype::Wall)) {
        return None;
    }
    Fired::about(Target::Object(other))
}

/// "Whenever this creature becomes blocked by a creature" (CR 509.3d, 603.2): each creature blocking this one is its own event, so
/// two blockers trigger it twice, and the other creature is the subject (`blocks_or_becomes_blocked`, read with the attacker
/// being this creature). Viashino Weaponsmith, Rabid Wolverines, Cave Tiger, Pygmy Troll and Vicious Battlerager print it,
/// Retaliation grants it, and Tel-Jilad Wolf asks it of artifact creatures.
pub fn becomes_blocked_by_a_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    if event.becomes_blocked_by()?.1 != asker.source {
        return None;
    }
    blocks_or_becomes_blocked(q, asker, event)
}

/// "Whenever this permanent enters or attacks" (CR 603.2, 603.6a): one triggered ability with two conditions, either its own entering the
/// battlefield or its own attack. Overlord of the Balemurk, Overlord of the Mistmoors, Sentinel of the Nameless City, Archon of Cruelty
/// Dragonhawk, Fate's Tempest and Dread Osseosaur print it. The `listens` mask is `ZONE_CHANGE` and `ATTACKS`.
pub fn this_enters_or_attacks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_enters(q, source, event).or_else(|| this_attacks(q, source, event))
}

/// "Whenever this creature enters or deals combat damage to a player" (CR 603.2, 603.6a, 510.2): one triggered ability with two
/// events. Tomebound Lich and Kitsune, Dragon's Daughter print it.
pub fn this_enters_or_deals_combat_damage_to_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_enters(q, source, event).or_else(|| deals_combat_damage_to_player(q, source, event))
}

/// "When you sacrifice this permanent" (CR 603.2, 701.21a): its controller sacrificing it, read as it last was on the battlefield.
/// It looks back (CR 603.10a). Disturbing Mirth and Ordeal of Nylea print it. The `listens` mask is `ZONE_CHANGE`.
pub fn you_sacrifice_this(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    if sacrificed_by(q, asker.controller, event) == Some(asker.source) { Fired::PLAIN } else { None }
}

/// "Whenever this creature becomes blocked by a [color] creature" (CR 509.3d, 603.2): `becomes_blocked_by_a_creature` for a blocker that
/// is `COLOR` (a `Color` as `u8`) as it blocks, the colour a word of the source's text (CR 612.2). Phyrexian Slayer prints it with
/// white, Phyrexian Reaper with green.
pub fn becomes_blocked_by_creature_of_color<const COLOR: u8>(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let fired = becomes_blocked_by_a_creature(q, asker, event)?;
    let (blocker, _) = event.becomes_blocked_by()?;
    q.chars(blocker).colors.has(q.words(asker.source).color(Color::ALL[COLOR as usize])).then_some(fired)
}

/// "When this permanent enters and when you sacrifice it" (CR 603.2, 603.6a, 701.21a): one triggered ability with two conditions,
/// its own entering the battlefield, or its controller sacrificing it, read as it last was on the battlefield, which looks back
/// (CR 603.10a). Carrot Cake and Heaped Harvest print it. The `listens` mask is `ZONE_CHANGE`.
pub fn this_enters_or_you_sacrifice_it(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    this_enters(q, asker.source, event).or_else(|| you_sacrifice_this(q, asker, event))
}

/// "Whenever this creature attacks" where the ability is about whom it attacks: the player attacked, or the
/// planeswalker or battle (CR 508.5). The defender is the trigger's subject. Generous Plunderer and Otharri, Sun's
/// Glory print it.
pub fn this_attacks_defender(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender, .. } if *attacker == source => Fired::about(*defender),
        _ => None,
    }
}

/// "Whenever equipped creature attacks" (CR 508.1m, 301.5): the creature this Equipment is attached to attacks. Adaptive
/// Omnitool and Argentum Armor print it. `attached_creature_attacks_subject` carries the creature as the subject.
pub fn equipped_creature_attacks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.attached_to(source) == Some(*attacker) => Fired::PLAIN,
        _ => None,
    }
}

/// `equipped_creature_attacks` with the attacking creature as the trigger's subject, for an ability that does something
/// to it ("it gains ..."); the creature an Aura enchants is attached the same way ("enchanted creature attacks"). Bone Sabres
/// and Strength-Testing Hammer (Equipment) and Chorale of the Void and Writ of Passage (Auras) print it.
pub fn attached_creature_attacks_subject(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.attached_to(source) == Some(*attacker) => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// The original Equipment-specific name has the same attached-creature subject contract.
pub use attached_creature_attacks_subject as equipped_creature_attacks_subject;

/// "Whenever this creature or equipped creature attacks" on an Equipment with reconfigure (CR 508.1m, 603.2, 702.151b): its own
/// attack while it is a creature, or that of the creature it is attached to. The attacking creature is the trigger's subject
/// ("it"). An attached Equipment isn't a creature, so one attack never matches both ways. Chainflail Centipede, Razorfield
/// Ripper and Tanuki Transplanter print it.
pub fn this_or_equipped_creature_attacks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_attacks_subject(q, source, event).or_else(|| attached_creature_attacks_subject(q, source, event))
}

/// "Whenever this creature or equipped creature deals combat damage to a player" on an Equipment with reconfigure (CR 510.2,
/// 603.2c, 702.151b): more than 0 combat damage dealt by the Equipment itself while it is a creature, or by the creature it is
/// attached to. The creature that dealt it is the trigger's subject ("it"), not the Equipment and not the player. Acquisition
/// Octopus and Ogre-Head Helm print it.
pub fn this_or_equipped_creature_deals_combat_damage_to_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && (*dealer == source || q.attached_to(source) == Some(*dealer)) =>
        {
            Fired::about(Target::Object(*dealer))
        }
        _ => None,
    }
}

/// "Whenever equipped creature deals combat damage" (CR 510.2, 603.2c): the creature this Equipment is attached to dealing more
/// than 0 combat damage, to anything. Damage dealt together is one event, so it is made a trigger by
/// `EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE`: however many recipients, it triggers once. Umezawa's Jitte and Lost Jitte print it.
pub fn equipped_creature_deals_combat_damage(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, amount, kind, .. } if kind.is_combat() && *amount > 0 && q.attached_to(source) == Some(*dealer) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever equipped creature deals combat damage to a player" (CR 510.2, 603.2c): the creature this Equipment is attached to
/// dealing more than 0 combat damage to a player; each such event is one player and one trigger. The player is the trigger's
/// subject, with the amount in bounded `data[0]`; `.damage_amount()` freezes the bounded amount ("that damage"). Bloodforged Battle-Axe, Orcrist, Goblin Cleaver and Buster
/// Sword print it.
pub fn equipped_creature_deals_combat_damage_to_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.attached_to(source) == Some(*dealer) =>
        {
            Some(Fired { subject: Target::Player(*p), data: [*amount, 0] })
        }
        _ => None,
    }
}

/// Compatibility name for `equipped_creature_deals_combat_damage_to_player`; `.damage_amount()` carries the bounded matched damage quantity.
pub fn equipped_creature_deals_combat_damage_to_player_event(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    equipped_creature_deals_combat_damage_to_player(q, source, event)
}

/// "Whenever an enchanted creature you control deals combat damage to a player" (CR 510.2, 603.2c): more than 0 combat damage
/// dealt to a player by a creature you control that an Aura, whoever controls it, is attached to (CR 303.4b). Each creature's
/// damage is its own event, so each one triggers. The player it was dealt to is the trigger's subject. Ellivere of the Wild Court prints it.
pub fn enchanted_creature_you_control_deals_combat_damage_to_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.controller(*dealer) == q.obj(source).controller && q.battlefield_source_is_enchanted(*dealer) =>
        {
            Some(Fired { subject: Target::Player(*p), data: [*amount, 0] })
        }
        _ => None,
    }
}

/// "Whenever this Equipment becomes attached to a creature" (CR 701.3a, 301.5, 603.2): this Equipment (or Aura) became
/// attached to a creature on the battlefield - by equip or reconfigure, by an effect that attaches it, moved from another
/// creature, or entering attached - and not when an attach to the creature it is already on does nothing (CR 701.3b), nor
/// on phasing in (CR 702.26j). The creature is the trigger's subject ("that creature"). Assimilation Aegis, Blade of
/// Shared Souls, Enormous Energy Blade, Inchblade Companion and Killer Cosplay print it.
pub fn this_becomes_attached_to_a_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attached { attachment, to: Target::Object(host), .. }
            if *attachment == source && q.is_on_battlefield(*host) && q.chars(*host).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*host))
        }
        _ => None,
    }
}

/// `this_becomes_attached_to_a_creature` as a trigger condition: `triggered(THIS_BECOMES_ATTACHED_TO_A_CREATURE, ..)`.
pub const THIS_BECOMES_ATTACHED_TO_A_CREATURE: Trigger = when(EventMask::ATTACHED, this_becomes_attached_to_a_creature);

/// "Whenever this Equipment becomes unattached from a permanent" (CR 701.3d): any way it ends, judged looking back in time
/// (CR 603.10c), so the Equipment leaving the battlefield triggers it. The permanent it was attached to is the trigger's subject
/// ("that permanent"). Grafted Exoskeleton and Grafted Wargear print it.
pub fn this_becomes_unattached(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Unattached { attachment, from, .. } if *attachment == source => Fired::about(Target::Object(*from)),
        _ => None,
    }
}

/// `this_becomes_unattached` as a trigger condition: `triggered(THIS_BECOMES_UNATTACHED, ..)`.
pub const THIS_BECOMES_UNATTACHED: Trigger = when(EventMask::UNATTACHED, this_becomes_unattached);

/// "Whenever enchanted player is attacked" (CR 508.1m, 303.4): a creature attacks the player this Curse is attached to,
/// directly. The attacking creature is the trigger's subject. Curse of Opulence and Curse of Predation print it.
pub fn enchanted_player_attacked(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if q.obj(source).attached_player == Some(*p) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Whenever a player attacks enchanted player with one or more creatures" (CR 508.1m, 603.2c, 303.4), with `once_per_batch` and
/// `batch_by_data`: the creatures one player declares as attackers of the player this Aura is attached to are one batch (`data[1]` is
/// that attacking player, the ability's subject). A creature that attacks a planeswalker does not attack its controller. Curse of
/// Chaos, Curse of Inertia and Curse of Shallow Graves print it.
pub fn player_attacks_enchanted_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let creature = enchanted_player_attacked(q, source, event)?.subject.object()?;
    let attacking = q.controller(creature);
    Some(Fired { subject: Target::Player(attacking), data: [0, u32::from(attacking.0)] })
}

/// "Whenever you attack" (CR 508.1m): the controller declares attackers, whatever their number. Guide of Souls and Inti,
/// Seneschal of the Sun print it.
pub fn you_attack(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you attack" with the number of attackers as the trigger's data (`data[0]`, CR 508.1m): the controller's declaration
/// fires once, carrying how many creatures it declared. Grand Warlord Radha and Screaming Swarm print it.
pub fn you_attack_counting_attackers(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, count } if *player == me.controller => Some(Fired { subject: Target::None, data: [*count, 0] }),
        _ => None,
    }
}

/// "Whenever one or more creatures attack" (CR 508.1m, 603.2c): one declaration, whatever the number of attackers and whichever
/// player declares them, is one trigger; a declaration of no attackers is none. Duelist's Heritage and Roar of Resistance print it.
pub fn one_or_more_creatures_attack(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { .. } => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a player attacks" (CR 508.3d): once for each declaration of attackers, by any player, the ability's controller too. That
/// player is the trigger's subject. Mirkwood Trapper, Norn's Decree and Total War ("with one or more creatures") print it.
pub const A_PLAYER_ATTACKS: Trigger = when_asked(EventMask::ATTACKERS_DECLARED, |_, _, event| match event {
    Event::AttackersDeclared { player, .. } => Fired::about(Target::Player(*player)),
    _ => None,
});

/// "Whenever you attack a player" (CR 508.1m, 506.2): once for each player the controller attacks, however many of their
/// creatures attack that player - the declaration's first creature attacking that player is the event (a creature attacking a
/// planeswalker or battle is not attacking a player, CR 508.1b). Each declaration is its own: an additional combat phase's
/// attack on the same player triggers it again (CR 508.1m), and a creature put onto the battlefield attacking was never
/// declared (CR 508.4) and triggers nothing. The ability is about the player attacked ("that player"). Horizon Explorer (its
/// ruling: it triggers once for each player you attack) and Karazikar, the Eye Tyrant print it.
pub fn you_attack_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. }
            if q.controller(*attacker) == me.controller
                && q.state().attackers.iter().find(|a| a.target == Target::Player(*p)).is_some_and(|a| a.id == *attacker) =>
        {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

/// "Whenever one or more [subtype] you control attack a player" (CR 508.1, 603.2c): a creature of the subtype under the ability's
/// controller's control (`SUBTYPE` a `Subtype` as `u16`, `lands::sub`, read through the words of the source's text, CR 612.2),
/// declared as an attacker of a player rather than a planeswalker or battle. Each player attacked is a batch of its own
/// (`batch_by_data` on the defender), so the ability triggers once for each player they attack, whatever their number. A creature
/// put onto the battlefield attacking was never declared as an attacker (CR 508.4) and triggers nothing. The player attacked is
/// the subject ("that player controls", `targets::controlled_by_that_player`). Attuma, Atlantean Warlord (Merfolk), Meriadoc
/// Brandybuck (Halflings), Firkraag, Cunning Instigator (Dragons) and Gornog, the Red Reaper (Warriors) print it.
pub fn one_or_more_of_subtype_you_control_attack_a_player<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(player), .. }
            if q.controller(*attacker) == me.controller && q.chars(*attacker).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Some(Fired { subject: Target::Player(*player), data: [0, player.0 as u32] })
        }
        _ => None,
    }
}

/// "Whenever a creature deals combat damage to one of your opponents" (CR 510.2, 603.2), whoever controls the creature: one trigger
/// for each creature that deals combat damage to a player who is an opponent of the ability's controller. The creature is the
/// subject ("its controller") and the damaged player rides along in `data[0]` ("that opponent"), and in
/// `data[1]` for `batch_by_data`. Gonti, Night Minister prints it, and The Master, Mesmerist of a creature with skulk.
pub fn creature_deals_combat_damage_to_one_of_your_opponents(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.chars(*from).is(CardType::Creature) && q.state().opponents(me.controller).any(|o| o == *p) =>
        {
            Some(Fired { subject: Target::Object(*from), data: [u32::from(p.0), u32::from(p.0)] })
        }
        _ => None,
    }
}

/// "Whenever a creature deals combat damage to enchanted player" (CR 510.2, 603.2, 303.4), whoever controls the creature: one trigger for
/// each creature that deals combat damage to the player this Aura is attached to. The creature is the subject and that player rides
/// along in `data[0]` ("that player"). Curse of Hospitality and Curse of Stalked Prey print it.
pub const CREATURE_DEALS_COMBAT_DAMAGE_TO_ENCHANTED_PLAYER: Trigger = when(EventMask::DAMAGE, |q, source, event| match event {
    Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
        if kind.is_combat() && *amount > 0 && q.chars(*from).is(CardType::Creature) && q.obj(source).attached_player == Some(*p) =>
    {
        Some(Fired { subject: Target::Object(*from), data: [u32::from(p.0), 0] })
    }
    _ => None,
});

/// "Whenever a goaded creature deals combat damage to one of your opponents" (CR 510.2, 603.2, 701.15a): goaded by any player, as the
/// damage is dealt. The Rani prints it, and Puppet Master, String Puller "whenever one or more goaded creatures", with
/// `once_per_batch` and `batch_by_data`: one trigger for each opponent damaged (CR 603.2c).
pub const GOADED_CREATURE_DEALS_COMBAT_DAMAGE_TO_ONE_OF_YOUR_OPPONENTS: Trigger = when_asked(EventMask::DAMAGE, |q, me, event| {
    creature_deals_combat_damage_to_one_of_your_opponents(q, me, event)
        .filter(|fired| fired.subject.object().is_some_and(|creature| !q.goaders(creature).is_empty()))
});

/// "Whenever one or more creatures attack one of your opponents" (CR 508.1m, 603.2c), with `once_per_batch` and `batch_by_data`: the
/// creatures declared as attackers of one opponent are one batch, a different one for each opponent attacked (`data[1]` is the
/// player). Any creature counts, whoever controls it; one attacking a planeswalker or a battle does not. "Your" is the controller of
/// the ability, a delayed one's too (CR 603.7d). Garruk, Curse Breaker and Frenzied Gorespawn print it.
pub fn creature_attacks_one_of_your_opponents(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if q.state().opponents(me.controller).any(|o| o == *p) => {
            Some(Fired { subject: Target::Object(*attacker), data: [0, p.0 as u32] })
        }
        _ => None,
    }
}

/// "Whenever you attack with creatures with total power `N` or greater" (CR 508.1m, 603.2): the controller declared attackers
/// whose powers, as they stood when the declaration was made, add up to `N` or more (signed, CR 107.1b). The declaration is
/// the event: the creatures attacking now are those it declared (none put onto the battlefield attacking, CR 508.4), and no
/// attack trigger has resolved to change a power, so power gained later does not count. Desert Were-Worm (12) and Ugin's
/// Mastery (6) print it.
pub fn you_attack_with_total_power_at_least<const N: i32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. }
            if *player == me.controller && q.state().attackers.iter().map(|a| q.chars(a.id).power.map_or(0, i32::from)).sum::<i32>() >= N =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you gain life for the first time each turn" (CR 119.3, 603.2): life was gained, and none was before it this turn -
/// the history is as it was just before the events of this time, so it holds the earlier gains only. A turn's later gains don't
/// trigger it (CR 603.2: the trigger event is the first gain itself, not a limit on how often it triggers). Several gains at one
/// time - two creatures with lifelink dealing combat damage together (CR 702.15e) - are each a match and one first time: the
/// trigger condition is `YOU_GAIN_LIFE_FOR_THE_FIRST_TIME_EACH_TURN`, or another made of this with `Trigger::for_the_first_time`
/// (Cat Collector's "during each of your turns").
pub fn you_gain_life_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta, .. } if *delta > 0 && *player == me.controller && q.history().life_gained(me.controller) == 0 => Fired::PLAIN,
        _ => None,
    }
}

/// `you_gain_life_for_the_first_time_each_turn` as a trigger condition. Leech Collector and Vanguard Seraph print it.
pub const YOU_GAIN_LIFE_FOR_THE_FIRST_TIME_EACH_TURN: Trigger =
    when_asked(EventMask::LIFE_CHANGE, you_gain_life_for_the_first_time_each_turn).for_the_first_time();

/// "Whenever you lose life for the first time each turn" (CR 119.3, 603.2): `you_gain_life_for_the_first_time_each_turn` for a loss of
/// life, which damage causes too (CR 120.3a) and a payment of life is (CR 119.4). Several losses at one time are one first time: the
/// trigger condition is `YOU_LOSE_LIFE_FOR_THE_FIRST_TIME_EACH_TURN`.
pub fn you_lose_life_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta, .. } if *delta < 0 && *player == me.controller && q.history().life_lost(me.controller) == 0 => Fired::PLAIN,
        _ => None,
    }
}

/// `you_lose_life_for_the_first_time_each_turn` as a trigger condition. Intermediate Chirography and Gonti's Machinations print it.
pub const YOU_LOSE_LIFE_FOR_THE_FIRST_TIME_EACH_TURN: Trigger =
    when_asked(EventMask::LIFE_CHANGE, you_lose_life_for_the_first_time_each_turn).for_the_first_time();

/// "Whenever you attack with `N` or more creatures" (CR 508.1, 603.2): one trigger for the declaration of attackers, whose count
/// is the creatures declared together, so a creature put onto the battlefield attacking afterwards (CR 508.4) is not in it.
/// Military Intelligence (two) and Armasaur Guide (three) print it.
pub fn you_attack_with_at_least<const N: u32>(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, count } if *player == me.controller && *count >= N => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever `creature` and at least one other creature attack" (CR 508.1, 603.2): one declaration of two or more attackers with
/// `creature` among them; a creature put onto the battlefield attacking afterwards (CR 508.4) is no part of it. With the
/// ability's own source as `creature` it is the trigger of Sokka, Lateral Strategist (use it as the `when` condition directly);
/// Glimmer Lens passes the creature it equips.
pub fn creature_attacks_with_another(q: &dyn Query, creature: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { count, .. } if *count >= 2 && q.is_attacking(creature) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this creature and at least two other creatures attack" (CR 508.1, 603.2): one declaration of three or more attackers
/// with the ability's own source among them; a creature put onto the battlefield attacking (CR 508.4) is no part of it.
/// Haazda Marshal prints it (use it as the `when` condition). `creature_attacks_with_another`, for three.
pub fn this_and_at_least_two_others_attack(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { count, .. } if *count >= 3 && q.is_attacking(me.source) => Fired::PLAIN,
        _ => None,
    }
}

fn annihilate<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    annihilate_n(g, item, u32::from(N))
}

/// Annihilator's resolution (CR 702.86a) for an N worked out as it resolves: the defending player sacrifices `n`
/// permanents. Ulamog, the Defiler's "annihilator X, where X is the number of +1/+1 counters on it" calls it, with its
/// own `triggered(ANNIHILATOR, ..)`.
pub fn annihilate_n(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    // The defending player of the creature with annihilator (CR 508.5), whatever has become of what it attacked.
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    crate::sacrifice_chosen(g, defending, item.object, n, |_| true).map(drop)
}

/// Annihilator's trigger (CR 702.86a): "whenever this creature attacks", about the player or permanent it attacks.
pub const ANNIHILATOR: Trigger = when(EventMask::ATTACKS, this_attacks_defender);

/// Cascade (CR 702.85a): "When you cast this spell, exile cards from the top of your library until you exile a nonland
/// card that costs less. You may cast it without paying its mana cost. Put all cards exiled this way that weren't cast
/// on the bottom of your library in a random order." Bloodbraid Challenger and Bloodbraid Elf print it.
pub const CASCADE: AbilityDef = triggered(CAST_THIS_SPELL, cascade_resolves, "Cascade");

/// Whether `spell` has cascade as it was cast (CR 702.85a): its own cascade ability, or one a static granted it (Imoti grants
/// a delayed cascade). Cascade's ability text is "Cascade", so that is how it is recognized. Aurora Phoenix and The First Doctor
/// ask it.
fn has_cascade(q: &dyn Query, spell: ObjectId) -> bool {
    q.history().cast_of(spell).is_some_and(|c| {
        c.chars(q).abilities.iter().flatten().any(|&r| q.triggered_ability(r).is_some_and(|t| t.text == "Cascade"))
    })
}

/// "Whenever you cast a spell with cascade" (CR 603.2, 601.2i, 702.85a): a spell the ability's controller cast, read as it was cast;
/// in a graveyard that is the card's owner (CR 109.5). Aurora Phoenix and The First Doctor print it.
pub fn you_cast_a_spell_with_cascade(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player == me.controller && has_cascade(q, *spell) { Fired::PLAIN } else { None }
}

/// "When a spell or ability an opponent controls causes you to discard this card" (CR 701.9a, 609.1): the discard of this card,
/// wherever it ends (`WHERE_A_DISCARD_ENDS`, the zones an ability with this condition functions in, CR 113.6k), by an effect of a
/// spell or ability of an opponent of the player discarding it; a discard paid as a cost, or the cleanup step's, has no
/// effect causing it (`Query::effect_controller`). The subject is the controller of that spell or ability, Psychic Purge's "that
/// player"; Quagnoth, which returns to its owner's hand, prints it without one.
pub fn an_opponent_makes_you_discard_this(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Discarded { player, card, .. } if *card == source => {
            let by = q.effect_controller()?;
            q.state().opponents(*player).any(|opponent| opponent == by).then(|| Fired::about(Target::Player(by))).flatten()
        }
        _ => None,
    }
}

/// `an_opponent_makes_you_discard_this` as a trigger condition.
pub const AN_OPPONENT_MAKES_YOU_DISCARD_THIS: Trigger = when(EventMask::DISCARDED, an_opponent_makes_you_discard_this);

/// "When you discard this card" (CR 701.9a, 603.2, 113.6k): this card is discarded, whoever or whatever made its owner
/// discard it. The event names the card in the zone it ended in, so the ability must function there: `functions_in(WHERE_A_DISCARD_ENDS)`.
/// Bartered Cow and Titanbones, Towering Heart print it.
pub fn you_discard_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Discarded { card, .. } if *card == source => Fired::PLAIN,
        _ => None,
    }
}

/// `you_discard_this` as a trigger condition.
pub const YOU_DISCARD_THIS: Trigger = when(EventMask::DISCARDED, you_discard_this);

/// "When you cycle this card" (CR 702.29c): "When you discard this card to pay an activation cost of a cycling ability",
/// typecycling's included (CR 702.29f), from whatever zone the card winds up in (`WHERE_A_DISCARD_ENDS`). `Event::Cycled`
/// names the card where the discard put it, which is the ability's source. The ability is about the card cycled; `data`
/// is about the cycling ability that discarded it, found where it stands on the stack as the trigger is collected (CR 602.2b,
/// 603.2) - its object is the card as it was in the hand (CR 400.7). `data[0]` is its X then, which "up to X target" counts its
/// targets by (`AbilityDef::counted_by_amount`, CR 603.3d: Rampaging War Mammoth), 0 for a cost without one; `data[1]` names it
/// (`StackItem::serial`; `u32::MAX` for none), for its X later (`x_of_that_cycling`). Shark Typhoon, Krosan Tusker, Renewed Faith
/// and Decree of Pain print it.
pub fn you_cycle_this_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Cycled { card, player } = *event else { return None };
    if player != me.controller || card != me.source {
        return None;
    }
    let cycling = q.state().stack.iter().rev().find(|i| i.kind == StackKind::Activated && q.obj(i.object).became == Some(card));
    Some(Fired { subject: Target::Object(card), data: cycling.map_or([0, u32::MAX], |i| [i.x, i.serial]) })
}

/// The X of the cycling cost paid, for "when you cycle this card" (CR 107.3e: the X of the ability this one refers to), `data` being
/// what `you_cycle_this_card` carries (`StackItem::data`, `Query::event_data`): the cycling ability's X as it is now, which an effect may
/// have changed since the cost was paid, or as it last was on the stack (CR 608.2h). None with no cycling ability to read, as where a
/// target's filter is asked outside a trigger. Shark Typhoon, Valor's Flagship and Webstrike Elite read it.
pub fn x_of_that_cycling(q: &dyn Query, data: [u32; 2]) -> Option<u32> {
    let state = q.state();
    let on_stack = state.stack.iter().find(|i| i.kind == StackKind::Activated && i.serial == data[1]);
    on_stack.or_else(|| state.left_ability(data[1])).map(|i| i.x)
}

pub const YOU_CYCLE_THIS_CARD: Trigger = when_asked(EventMask::CYCLED, you_cycle_this_card).functions_in(WHERE_A_DISCARD_ENDS);

/// "Whenever a player cycles a card" (CR 702.29d): any player's cycling, the ability's controller included, once for each card
/// cycled (a card discarded to pay a typecycling cost is cycled too, CR 702.29f). The trigger is about the player who cycled it.
/// Fleeting Aven, Lightning Rift and Astral Slide print it.
pub fn a_player_cycles_a_card(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Cycled { player, .. } => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

pub const A_PLAYER_CYCLES_A_CARD: Trigger = when_asked(EventMask::CYCLED, a_player_cycles_a_card);

/// "Whenever you cycle a card" (CR 702.29c): any card, whatever gave it cycling, cycled by this ability's controller. Jo Grant,
/// Reptilian Reflection and Snare Tactician print it.
pub fn you_cycle_a_card(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Cycled { player, .. } if player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub const YOU_CYCLE_A_CARD: Trigger = when_asked(EventMask::CYCLED, you_cycle_a_card);

/// "When this card becomes plotted" (CR 702.170a): the ability of a card with plot, functioning in exile where the plot action (or an
/// effect that says it becomes plotted) has just put it (CR 113.6k). `Event::Plotted` names the card where it is in exile, the ability's
/// source. Aloe Alchemist and Longhorn Sharpshooter print it.
fn this_becomes_plotted(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Plotted { card, .. } if *card == source => Fired::PLAIN,
        _ => None,
    }
}

pub const THIS_BECOMES_PLOTTED: Trigger = when(EventMask::PLOTTED, this_becomes_plotted).functions_in(ZoneKinds::of(&[ZoneKind::Exile]));

fn cycle_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    Ok(())
}

/// Cycling [cost] (CR 702.29a): "[cost], Discard this card: Draw a card", from the hand. `text` is the ability's
/// full text, which a scenario's `Ability:` matches.
pub const fn cycling(mana: ManaCost, text: &'static str) -> AbilityDef {
    ability(crate::cycling::cost(mana), cycle_draw, text)
        .from(ZoneKind::Hand)
        .cycling()
}

/// Cycling whose cost is no mana (CR 702.29a): "[price], Discard this card: Draw a card", from the hand. `price` is all of the cost
/// but the discard, `text` the ability's full text. Street Wraith ("Cycling—Pay 2 life") and Edge of Autumn
/// ("Cycling—Sacrifice a land") print it.
pub const fn cycling_with_cost(price: Cost, text: &'static str) -> AbilityDef {
    ability(price.and(part(&crate::cycling::DISCARD, 1)), cycle_draw, text)
        .from(ZoneKind::Hand)
        .cycling()
}

/// "Whenever a creature you control becomes blocked" (CR 509.1h, 603.2), as General Marhault Elsdragon, Gustcloak Savior and Cunning
/// Evasion print it: once for each creature of yours that becomes blocked, however
/// many creatures block it, that creature the subject; with `once_per_batch`, "whenever one or more creatures you control become
/// blocked" (CR 603.2c). Hezrou, Norin, Swift Survivalist, Neyith of the Dire Hunt, Unstoppable Ash and Close Quarters print it.
pub fn creature_you_control_becomes_blocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameBlocked { attacker } if q.controller(*attacker) == me.controller => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// Whether the creature declared as an attacker is the only one (CR 506.5: "a creature attacks alone if it's the only creature
/// declared as an attacker during the declare attackers step").
fn attacks_alone(q: &dyn Query) -> bool {
    q.state().attackers.len() == 1
}

pub use cantrip_api::intrinsic::creature_you_control_attacks_alone;

/// "Whenever a Samurai or Warrior you control attacks alone" (CR 506.5, 508.1m): `creature_you_control_attacks_alone`, the
/// attacker having one of those two creature types as they are read through the words of the source's text (CR 612.2), a
/// changeling having both. The ability is about that creature. Raiyuu, Storm's Edge and Ancestral Katana print it.
pub fn samurai_or_warrior_you_control_attacks_alone(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = creature_you_control_attacks_alone(q, me, event)?;
    let Target::Object(attacker) = fired.subject else { return None };
    let (chars, words) = (q.chars(attacker), q.words(me.source));
    (chars.has_subtype(words.subtype(Subtype::Samurai)) || chars.has_subtype(words.subtype(Subtype::Warrior))).then_some(fired)
}

/// "Whenever this creature attacks alone" (CR 506.5, 508.1m): its own attack, the only creature declared as an attacker. Luke
/// Cage, Power Man and Bob, Reluctant HYDRA Agent print it.
pub fn this_attacks_alone(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker == source && attacks_alone(q) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever equipped creature attacks alone" (CR 506.5, 508.1m, 301.5): the creature this Equipment is attached to is the only
/// creature declared as an attacker. The ability is about that creature ("untap it"). S.H.I.E.L.D. Spy Kit and Bilbo's Ring
/// print it.
pub fn equipped_creature_attacks_alone(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if attacks_alone(q) && q.attached_to(source) == Some(*attacker) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Whenever a creature you control attacks a player alone" (CR 506.5, 508.1): the only creature declared as an attacker,
/// attacking a player rather than a planeswalker or battle, and controlled by this ability's controller. The ability is
/// about that attacker. Jiang Yanggu, Alone and Yuriko, Blade of the Mighty print it.
pub fn creature_you_control_attacks_a_player_alone(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(_), .. }
            if q.state().attackers.len() == 1 && q.controller(*attacker) == q.controller(source) =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "That creature gets +1/+1 until end of turn" (CR 611.2a): the creature the trigger is about, as it resolves. Exalted and
/// Agents of S.H.I.E.L.D. print it.
pub fn subject_gets_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    subject_gets::<1, 1>(g, item)
}

/// "It gets +`P`/+`T` until end of turn" (CR 611.2a): the creature the trigger is about, if it is still on the battlefield. Chainflail
/// Centipede and Tattered Ratter (+2/+0) print it.
pub fn subject_gets<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        crate::pump(g, item.object, creature, P, T);
    }
    Ok(())
}

/// "It gets +`P`/+`T` and gains haste until end of turn" (CR 611.2a, 702.10): the creature the trigger is about, both at once. One that
/// has left the battlefield by then is a new object (CR 400.7), so nothing happens. Enduring Courage and Ogre Battledriver print it.
pub fn subject_gets_and_gains_haste<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        instruction(g, |g| {
            crate::pump(g, item.object, creature, P, T);
            crate::haste_until_end_of_turn(g, item.object, creature);
        });
    }
    Ok(())
}

/// "Whenever you cast a permanent spell using mana produced by this permanent" (CR 601.2h, 603.2): a spell its controller cast, a
/// permanent spell as it is on the stack (CR 110.4a), some of whose total cost was paid with mana this permanent produced -
/// however little, and with whatever else. The ability is about the spell. The Myriad Pools and Tecutlan, the Searing Rift print it.
pub fn permanent_spell_cast_with_this_permanents_mana(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. }
            if player == me.controller && crate::targets::is_permanent_card(&q.chars(spell)) && q.history().cast_using_mana_from(spell, me.source) =>
        {
            Fired::about(Target::Object(spell))
        }
        _ => None,
    }
}

/// Exalted (CR 702.83a): "Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn."
/// Ignoble Hierarch and Noble Hierarch print it word for word.
pub const EXALTED: AbilityDef = cantrip_api::intrinsic::EXALTED_ABILITY;

/// "When this creature enters, if its squad cost was paid": an unpaid cast, or a token copy, does not trigger at all.
fn entered_squadded(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if *new == source && to.is(ZoneKind::Battlefield) && q.obj(source).kicked > 0 => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// Create a token that's a copy of it for each time its squad cost was paid, all at once, from its copiable values
/// as the ability resolves.
fn squad_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = g.obj(item.object).kicked;
    if times > 0 {
        g.create_token_copies(item.object, item.controller, times)?;
    }
    Ok(())
}

/// Squad (CR 702.157a): the enters trigger. Securitron Squadron and Sicarian Infiltrator print it word for word; the
/// additional cost is the card's `kicker`.
pub const SQUAD: AbilityDef = triggered(when(EventMask::ZONE_CHANGE, entered_squadded), squad_copies, "Squad: When this creature enters, if its squad cost was paid, create a token that's a copy of it for each time its squad cost was paid.");

use cantrip_api::intrinsic::{ward_counter, ward_matches, ward_targeted_by, Declined};

/// A ward cost's question (CR 702.21a, 118.12a) in the words for each thing declining may do (`Declined`): asked of the
/// player whose spell or ability targeted, about that spell or the ability's source (`ward_targeted_by`). The payment is
/// offered, and taken, the same in every case (CR 118.12a: "unless that player pays" is offered whatever there is left to
/// counter); only what the words say declining does differs. One verb for all of them, which the bots read it by.
struct WardWords {
    /// A spell that can be countered: declining counters it.
    countered: Question,
    /// An ability that can be countered.
    ability_countered: Question,
    /// A spell that can't be countered (CR 101.2): declining counters nothing.
    cant_be_countered: Question,
    /// An ability a static ability keeps from being countered.
    ability_cant_be_countered: Question,
    /// A spell that has left the stack: there is nothing to counter.
    gone: Question,
    /// An ability that has left the stack.
    ability_gone: Question,
}

impl WardWords {
    /// The words ward's payment asks with now, about `subject`, the ward ability's "that spell or ability" (`ward_matches`):
    /// judged as it is asked, as the payment's own choices may have changed it.
    fn now(&'static self, g: &dyn Game, subject: Target) -> &'static Question {
        match Declined::now(g, subject) {
            Declined::Countered => &self.countered,
            Declined::AbilityCountered => &self.ability_countered,
            Declined::CantBeCountered => &self.cant_be_countered,
            Declined::AbilityCantBeCountered => &self.ability_cant_be_countered,
            Declined::NothingLeft if matches!(subject, Target::Ability(_)) => &self.ability_gone,
            Declined::NothingLeft => &self.gone,
        }
    }
}

/// A ward cost's `WardWords`: `pay` is what paying does, as the question begins ("Discard a card"); `on` where the targeting
/// spell's or ability's source is named (`{source}` in a yes-or-no question, `{subject}` in a payment's); `countered` the
/// detail and the declining button while declining counters; `uncountered` the detail while it counters nothing, with a
/// "Don't pay" button; `gone` the rest of the question once the spell, or the ability, has left the stack.
macro_rules! ward_words {
    (
        verb: $verb:literal, pay: $pay:literal, on: $on:literal, yes: $yes:literal, amount: $amount:literal, default: $default:literal,
        countered: ($detail:literal, $no:literal), uncountered: $not:literal, gone: ($gone:literal, $ability_gone:literal) $(,)?
    ) => {{
        const fn question(ask: &'static str, detail: &'static str, no: &'static str) -> Question {
            Question { yes_is_default: $default, ..Question::new($verb, ask, detail, $yes, no).amount($amount) }
        }
        WardWords {
            countered: question(concat!($pay, ", or ", $on, " is countered?"), $detail, $no),
            ability_countered: question(concat!($pay, ", or ", $on, "'s ability is countered?"), $detail, $no),
            cant_be_countered: question(concat!($pay, "? ", $on, " can't be countered"), $not, "Don't pay"),
            ability_cant_be_countered: question(concat!($pay, "? ", $on, "'s ability can't be countered"), $not, "Don't pay"),
            gone: question(concat!($pay, $gone), $not, "Don't pay"),
            ability_gone: question(concat!($pay, $ability_gone), $not, "Don't pay"),
        }
    }};
    // A yes-or-no question on the targeting spell or ability (`RequestKind::May`, its source named by `{source}`).
    (verb: $verb:literal, pay: $pay:literal, yes: $yes:literal, amount: $amount:literal $(,)?) => {
        ward_words! {
            verb: $verb, pay: $pay, on: "{source}", yes: $yes, amount: $amount, default: false,
            countered: ("Ward: what it targeted can't be targeted for free", "Let it be countered"),
            uncountered: "Declining counters nothing",
            gone: ("? {source} has left the stack", "? {source}'s ability has left the stack"),
        }
    };
}

/// What ward's discard cost asks the player whose spell or ability targeted, the question on that spell or ability.
static WARD_DISCARD: WardWords = ward_words! { verb: "DiscardUnlessCountered", pay: "Discard a card", yes: "Discard a card", amount: 0 };

/// What "counter that spell unless its controller discards a card" asks where no ward says it.
static DISCARD_OR_COUNTERED: WardWords = ward_words! {
    verb: "DiscardUnlessCountered", pay: "Discard a card", on: "{source}", yes: "Discard a card", amount: 0, default: false,
    countered: ("What it targeted counters it otherwise", "Let it be countered"),
    uncountered: "Declining counters nothing",
    gone: ("? {source} has left the stack", "? {source}'s ability has left the stack"),
};

/// What ward's discard-at-random cost asks: the payer chooses to pay, not which card goes.
static WARD_DISCARD_AT_RANDOM: WardWords =
    ward_words! { verb: "DiscardAtRandomUnlessCountered", pay: "Discard a card at random", yes: "Discard a card at random", amount: 0 };

/// Ward {N} (CR 702.21a): "Whenever this becomes the target of a spell or ability an opponent controls, counter it
/// unless that player pays {N}." A creature granted ward (Lavaspur Boots) has it from the granting card's delayed
/// abilities; Kappa Cannoneer prints it with {4}. Defined with the rules' own abilities, as a cloaked permanent has it
/// (CR 701.58a).
pub use cantrip_api::intrinsic::ward;

/// Ward's mana and life cost, paid or not (CR 702.21a, 118.12a): the payer may pay `mana` generic mana and `life` life
/// when they have that much life (CR 119.4; 0 life can always be paid, CR 119.4b), in one payment, and the spell or ability that
/// targeted is countered unless they do.
fn ward_pay_mana_and_life(g: &mut dyn Game, item: &StackItem, mana: u32, life: u32) -> Result<(), Suspend> {
    countered_unless_mana_and_life(g, item, PlayerId(item.data[0] as u8), mana, life)
}

/// `ward_pay_mana_and_life` of the payer given.
fn countered_unless_mana_and_life(g: &mut dyn Game, item: &StackItem, payer: PlayerId, mana: u32, life: u32) -> Result<(), Suspend> {
    let paid = (life == 0 || g.state().player(payer).life >= life as i32)
        && g.may_pay_worded(g.item_asker(item, payer), ward_targeted_by(item), Cost::mana(generic(mana)).plus_life(life), crate::countered_unless_paid(item.subject))?;
    if !paid {
        ward_counter(g, item);
    }
    Ok(())
}

fn ward_pay_life(g: &mut dyn Game, item: &StackItem, life: u32) -> Result<(), Suspend> {
    ward_pay_mana_and_life(g, item, 0, life)
}

/// "That ability" of a trigger on an ability's triggering that is about it (`Event::AbilityTriggered`, CR 603.2): as it is on the
/// stack, or as it last was there (CR 608.2h). None for one that was removed as it was put there, with no legal target (CR
/// 603.3d). Aboleth Spawn and Firebender Ascension print it.
pub fn that_ability(g: &dyn Game, item: &StackItem) -> Option<StackItem> {
    let Target::Ability(serial) = item.subject else { return None };
    g.state().ability_item(serial).copied()
}

/// "Its controller" of the spell or ability a trigger with ward's subject and data (`ward_matches`) is about (CR 608.2h): who
/// controls the spell as this resolves, or last controlled it if it has left the stack, whoever cast it. Nothing changes who
/// controls an ability. Ward says "that player" instead, the one who controlled it as it targeted (CR 702.21a).
fn its_controller(g: &dyn Game, item: &StackItem) -> PlayerId {
    item.subject.object().map_or(PlayerId(item.data[0] as u8), |spell| g.controller(spell))
}

/// "Counter that spell or ability unless its controller pays {N}" (CR 118.12a, 701.6a) after a trigger on "becomes the target of
/// a spell or ability an opponent controls" whose event carries what `ward_matches` does, or after one on an ability's triggering
/// (`Event::AbilityTriggered`) that carries the same of that ability: ward's payment and counter on a card that does not print ward,
/// asked of `its_controller`. Diffusion Sliver, Frost Titan and Strict Proctor print it with {2}, Unsettled Mariner and Valkmira,
/// Protector's Shield with {1}.
pub fn counter_that_spell_or_ability_unless_its_controller_pays<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = its_controller(&*g, item);
    countered_unless_mana_and_life(g, item, payer, u32::from(N), 0)
}

/// "Counter that spell or ability unless that player pays N life" (CR 118.12a, 119.4, 701.6a) after a trigger on "becomes the target
/// of a spell or ability an opponent controls" whose event carries what `ward_matches` does: `ward_life`'s payment and counter on a
/// card that does not print ward. "That player" is the opponent who controlled it as it targeted. Parnesse, the Subtle Brush prints
/// it with 4.
pub fn counter_that_spell_or_ability_unless_that_player_pays_life<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_pay_life(g, item, u32::from(N))
}

fn ward_mana_and_life_effect<const MANA: u8, const LIFE: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_pay_mana_and_life(g, item, u32::from(MANA), u32::from(LIFE))
}

/// Ward--{N}, Pay M life (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or ability an opponent controls,
/// counter it unless that player pays {N} and M life." Captain Howler, Sea Scourge and Gisa, the Hellraiser print it with {2} and 2
/// life, Ovika, Enigma Goliath with {3} and 3 life.
pub const fn ward_mana_and_life<const MANA: u8, const LIFE: u8>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_mana_and_life_effect::<MANA, LIFE>, text)
        .ward()
}

fn ward_life_effect<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_pay_life(g, item, u32::from(N))
}

/// Ward--Pay N life (CR 702.21a): "Whenever this becomes the target of a spell or ability an opponent controls, counter it
/// unless that player pays N life." Sedgemoor Witch prints it with 3.
pub const fn ward_life<const N: u8>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_life_effect::<N>, text)
        .ward()
}

fn ward_life_equal_to_power_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // The ward source's power as the ward ability resolves, or as it last was on the battlefield (CR 113.7a, 608.2h).
    // A power below 0 is 0 life (CR 107.1b); any other is a cost of that much life exactly, whatever a power can be.
    let power = g.chars(item.object).power.unwrap_or(0).max(0);
    ward_pay_life(g, item, power.unsigned_abs())
}

/// Ward--Pay life equal to this creature's power (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or
/// ability an opponent controls, counter it unless that player pays life equal to its power." The power is worked out as the
/// ward ability resolves, from the creature as it last existed if it has left the battlefield. Raubahn, Bull of Ala Mhigo
/// prints it.
pub const fn ward_life_equal_to_power(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_life_equal_to_power_effect, text)
        .ward()
}

fn ward_experience_counters_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // X is determined as the ward ability resolves, not as it triggers (CR 702.21b).
    let experience = g.state().player(item.controller).experience();
    ward_pay_mana_and_life(g, item, experience, 0)
}

/// Ward {X}, "where X is the number of experience counters you have" (CR 702.21a-b, 122.1): "Whenever this becomes the target of a
/// spell or ability an opponent controls, counter it unless that player pays {X}." Minthara, Merciless Soul prints it.
pub const fn ward_experience_counters(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_experience_counters_effect, text)
        .ward()
}

/// What ward's collect evidence cost asks the player whose spell or ability targeted (CR 118.12a, 701.59a): a payment,
/// named after the ward permanent, as ward {N}'s is (`COUNTERED_UNLESS_PAID`).
static WARD_COLLECT_EVIDENCE: WardWords = ward_words! {
    verb: "Countered", pay: "collect evidence", on: "{subject}", yes: "Collect evidence", amount: 0, default: false,
    countered: ("Ward: exile cards from your graveyard with enough total mana value, or it is countered", "Let it be countered"),
    uncountered: "Declining counters nothing",
    gone: ("? There is nothing left to counter", "? There is nothing left to counter"),
};

/// The collect evidence question's words as the payment asks, each time (`Wording`).
fn ward_collect_evidence_words(g: &dyn Game, subject: Target, _: &'static Question) -> &'static Question {
    WARD_COLLECT_EVIDENCE.now(g, subject)
}

fn ward_collect_evidence_effect<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = PlayerId(item.data[0] as u8);
    // The payer chooses the cards as they pay (CR 701.59a); one with too few cards to reach N can't choose to (CR 701.59b),
    // is not asked, and the spell or ability is countered.
    let wording = Wording::chosen(&WARD_COLLECT_EVIDENCE.countered, item.subject, ward_collect_evidence_words);
    if !g.may_pay_worded(g.item_asker(item, payer), ward_targeted_by(item), crate::collect_evidence::cost(N), wording)? {
        ward_counter(g, item);
    }
    Ok(())
}

/// Ward--Collect evidence N (CR 702.21a, 701.59a): "Whenever this becomes the target of a spell or ability an opponent
/// controls, counter it unless that player collects evidence N" - exiles cards with total mana value N or greater from their
/// graveyard. Axebane Ferox prints it with 4.
pub const fn ward_collect_evidence<const N: u32>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_collect_evidence_effect::<N>, text).ward()
}

fn ward_blight_effect<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = PlayerId(item.data[0] as u8);
    // A player with no creature can't blight and isn't asked (CR 701.68a, 118.12a).
    if !g.may_pay_worded(g.item_asker(item, payer), ward_targeted_by(item), crate::blight::cost(N), crate::countered_unless_paid(item.subject))? {
        ward_counter(g, item);
    }
    Ok(())
}

/// Ward--Blight N (CR 702.21a, 701.68a): "Whenever this becomes the target of a spell or ability an opponent controls, counter it
/// unless that player blights N" - puts N -1/-1 counters on a creature they control. Auntie Ool, Cursewretch prints it with 2.
pub const fn ward_blight<const N: u32>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_blight_effect::<N>, text).ward()
}

fn ward_waterbend_effect<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = PlayerId(item.data[0] as u8);
    // The payer pays {N} and may tap their untapped artifacts and creatures, each for one generic mana of it (CR 701.67a-b).
    if !g.may_pay_worded(g.item_asker(item, payer), ward_targeted_by(item), Cost::waterbend(u32::from(N), 0), crate::countered_unless_paid(item.subject))? {
        ward_counter(g, item);
    }
    Ok(())
}

/// Ward--Waterbend {N} (CR 702.21a, 701.67): "Whenever this becomes the target of a spell or ability an opponent controls,
/// counter it unless that player pays {N}. They can tap their artifacts and creatures to help. Each one pays for {1}."
/// The Unagi of Kyoshi Island prints it with 4.
pub const fn ward_waterbend<const N: u8>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_waterbend_effect::<N>, text).ward()
}

/// Whether the player whose spell or ability targeted pays ward's discard cost (CR 118.12a): a player with no card in hand
/// cannot pay and is not asked, nor is one whom the ward's controller's abilities can't make discard (CR 101.2; Tamiyo,
/// Collector of Tales's ruling: "something happens unless you discard" can't be paid); one who can is asked whether to, and
/// then which card - or, `at_random`, none: the card is taken at random (CR 701.9b).
fn ward_discard_paid(g: &mut dyn Game, item: &StackItem, by: ObjectId, at_random: bool) -> Result<bool, Suspend> {
    discard_paid(g, item, PlayerId(item.data[0] as u8), by, at_random, if at_random { &WARD_DISCARD_AT_RANDOM } else { &WARD_DISCARD })
}

/// `ward_discard_paid` of the payer and in the words given.
fn discard_paid(g: &mut dyn Game, item: &StackItem, payer: PlayerId, by: ObjectId, at_random: bool, words: &'static WardWords) -> Result<bool, Suspend> {
    if g.state().zone(Zone::hand(payer)).is_empty() || !may_cause(&*g, item.controller, payer, CauseKind::Discard) {
        return Ok(false);
    }
    let question = words.now(&*g, item.subject);
    if matches!(g.ask(payer, RequestKind::May { source: by, purpose: Purpose::Ask(question) })?, Answer::Yes) {
        if at_random {
            crate::discard_at_random(g, payer, 1);
        } else {
            crate::discard_chosen(g, payer, item.object, 1)?;
        }
        return Ok(true);
    }
    Ok(false)
}

fn ward_discard_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !ward_discard_paid(g, item, ward_targeted_by(item), false)? {
        ward_counter(g, item);
    }
    Ok(())
}

/// "counter that spell unless its controller discards a card" (CR 118.12a, 701.9a) where the ability isn't ward: the effect of a
/// trigger with ward's subject and data (`ward_matches`), paid as ward's discard is and asked of `its_controller`, without the
/// word ward. Reality Smasher prints it.
pub fn counter_unless_its_controller_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = its_controller(&*g, item);
    if !discard_paid(g, item, payer, ward_targeted_by(item), false, &DISCARD_OR_COUNTERED)? {
        ward_counter(g, item);
    }
    Ok(())
}

/// Ward--Discard a card (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or ability an opponent controls,
/// counter it unless that player discards a card." Sunset Saboteur prints it.
pub const fn ward_discard(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_discard_effect, text)
        .ward()
}

fn ward_discard_at_random_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !ward_discard_paid(g, item, ward_targeted_by(item), true)? {
        ward_counter(g, item);
    }
    Ok(())
}

/// Ward--Discard a card at random (CR 702.21a, 118.12, 701.9b): "Whenever this becomes the target of a spell or ability an
/// opponent controls, counter it unless that player discards a card at random." The player decides whether to pay; the card is
/// then taken at random from their hand. Alpharael, Stonechosen prints it.
pub const fn ward_discard_at_random(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_discard_at_random_effect, text).ward()
}

/// Ward's mana half of "discard a card or pay {N}": declining it is not yet a counter, the discard is offered next to a payer who
/// can make it, so the question says both ways out and its decline only that the mana is not paid.
static WARD_PAY_OR_DISCARD: WardWords = ward_words! {
    verb: "Countered", pay: "pay {cost}, or discard a card", on: "{subject}", yes: "Pay {cost}", amount: 0, default: true,
    countered: ("Ward: if you don't pay, you may discard a card instead (if you can); otherwise it is countered", "Don't pay"),
    uncountered: "Ward: if you don't pay, you may discard a card instead (if you can); declining both counters nothing",
    gone: ("? There is nothing left to counter", "? There is nothing left to counter"),
};

/// The mana half's words as the payment asks, each time (`Wording`).
fn ward_pay_or_discard_words(g: &dyn Game, subject: Target, _: &'static Question) -> &'static Question {
    WARD_PAY_OR_DISCARD.now(g, subject)
}

fn ward_discard_or_pay_effect<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let by = ward_targeted_by(item);
    let payer = PlayerId(item.data[0] as u8);
    // The cost is either one: the payer is asked about the mana first, and about the discard if they decline or can't pay.
    let wording = Wording::chosen(&WARD_PAY_OR_DISCARD.countered, item.subject, ward_pay_or_discard_words);
    if g.may_pay_worded(g.item_asker(item, payer), by, Cost { mana: generic(N as u32), ..Cost::NONE }, wording)? || ward_discard_paid(g, item, by, false)? {
        return Ok(());
    }
    ward_counter(g, item);
    Ok(())
}

/// Ward--Discard a card or pay {N} (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or ability an opponent
/// controls, counter it unless that player discards a card or pays {N}." The player pays one of the two. Titania, Rugged
/// Rumbler prints it with {2}.
pub const fn ward_discard_or_pay<const N: u8>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_discard_or_pay_effect::<N>, text)
        .ward()
}

/// What ward's poison cost asks the player whose spell or ability targeted, the question on that spell or ability.
fn ward_poison_question(n: u8) -> &'static WardWords {
    static FIVE: WardWords =
        ward_words! { verb: "PoisonUnlessCountered", pay: "Get five poison counters", yes: "Get five poison counters", amount: 5 };
    static ANY: WardWords =
        ward_words! { verb: "PoisonUnlessCountered", pay: "Get the poison counters", yes: "Get the poison counters", amount: 0 };
    match n {
        5 => &FIVE,
        _ => &ANY,
    }
}

fn ward_poison_effect<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payer = PlayerId(item.data[0] as u8);
    // A cost of getting counters can be paid by one who can get them (CR 118.3, 122.1, 101.2; Melira, Sylvok Outcast's "you
    // can't get poison counters"); they are asked, and the counters are given by the ward ability like any a player gets.
    if g.can_get_counters(payer, PlayerCounter::Poison) && {
        let question = ward_poison_question(N).now(&*g, item.subject);
        matches!(g.ask(payer, RequestKind::May { source: ward_targeted_by(item), purpose: Purpose::Ask(question) })?, Answer::Yes)
    } {
        g.give_poison(payer, u32::from(N));
        return Ok(());
    }
    ward_counter(g, item);
    Ok(())
}

/// Ward--Get N poison counters (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or ability an opponent
/// controls, counter it unless that player gets N poison counters." The Serpent Society prints it with five.
pub const fn ward_poison<const N: u8>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_poison_effect::<N>, text)
        .ward()
}

/// What ward's sacrifice cost asks the player whose spell or ability targeted, the question on that spell or ability.
fn ward_sacrifice_question(n: u8) -> &'static WardWords {
    static TWO: WardWords =
        ward_words! { verb: "SacrificeUnlessCountered", pay: "Sacrifice two permanents", yes: "Sacrifice two permanents", amount: 2 };
    static THREE: WardWords =
        ward_words! { verb: "SacrificeUnlessCountered", pay: "Sacrifice three permanents", yes: "Sacrifice three permanents", amount: 3 };
    static ANY: WardWords = ward_words! { verb: "SacrificeUnlessCountered", pay: "Sacrifice the permanents", yes: "Sacrifice them", amount: 0 };
    match n {
        2 => &TWO,
        3 => &THREE,
        _ => &ANY,
    }
}

/// What ward's "sacrifice N nonland permanents" asks the player whose spell or ability targeted.
fn ward_sacrifice_nonland_question(n: u8) -> &'static WardWords {
    static THREE: WardWords = ward_words! {
        verb: "SacrificeNonlandUnlessCountered", pay: "Sacrifice three nonland permanents", yes: "Sacrifice three nonland permanents", amount: 3,
    };
    static ANY: WardWords =
        ward_words! { verb: "SacrificeNonlandUnlessCountered", pay: "Sacrifice the nonland permanents", yes: "Sacrifice them", amount: 0 };
    match n {
        3 => &THREE,
        _ => &ANY,
    }
}

/// Ward--Sacrifice `n` of a kind of permanent (CR 702.21a, 118.12): counters the spell or ability that targeted unless the
/// player who controls it sacrifices `n` permanents they control that `kind` admits. A cost is paid only with what it needs
/// (CR 118.3): a player controlling fewer than `n` such permanents that they can sacrifice can't pay and is not asked - one
/// that can't be sacrificed pays nothing, and none does for a player whom the ward's controller's abilities can't make
/// sacrifice (CR 101.2; Tamiyo, Collector of Tales's ruling: "something happens unless you sacrifice" can't be paid). The payer then chooses which `n`, all sacrificed at once.
fn ward_sacrifice_among(
    g: &mut dyn Game,
    item: &StackItem,
    n: u8,
    kind: fn(&dyn Query, &Asker, ObjectId) -> bool,
    words: &'static WardWords,
) -> Result<(), Suspend> {
    let payer = PlayerId(item.data[0] as u8);
    let asker = g.item_asker(item, payer);
    // Only what the payer can sacrifice pays (CR 118.3, `Game::can_sacrifice`): a permanent that can't be sacrificed, or any
    // at all when the ward's controller can't cause them to sacrifice (CR 101.2), is no resource for it.
    let eligible: Vec<ObjectId> = g.permanents_of(payer).into_iter().filter(|&id| kind(&*g, &asker, id) && g.can_sacrifice(payer, id)).collect();
    if eligible.len() >= n as usize && {
        let question = words.now(&*g, item.subject);
        g.ask(payer, RequestKind::May { source: ward_targeted_by(item), purpose: Purpose::Ask(question) })? == Answer::Yes
    } {
        return crate::sacrifice_one_of(g, payer, item.object, u32::from(n), eligible).map(drop);
    }
    ward_counter(g, item);
    Ok(())
}

fn any_permanent(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

fn ward_sacrifice_effect<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_sacrifice_among(g, item, N, any_permanent, ward_sacrifice_question(N))
}

fn ward_sacrifice_nonland_effect<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_sacrifice_among(g, item, N, crate::targets::filters::nonland, ward_sacrifice_nonland_question(N))
}

/// Ward--Sacrifice N nonland permanents (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or ability an
/// opponent controls, counter it unless that player sacrifices N nonland permanents." Valgavoth, Terror Eater prints it with
/// three.
pub const fn ward_sacrifice_nonland<const N: u8>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_sacrifice_nonland_effect::<N>, text)
        .ward()
}

/// Ward--Sacrifice N permanents (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or ability an opponent
/// controls, counter it unless that player sacrifices N permanents." Emrakul, the Exigent Doom prints it with three,
/// Ulamog, the Defiler with two.
pub const fn ward_sacrifice<const N: u8>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_sacrifice_effect::<N>, text)
        .ward()
}

/// What ward's "sacrifice a Food" asks the player whose spell or ability targeted, the question on that spell or ability.
static WARD_SACRIFICE_FOOD: WardWords =
    ward_words! { verb: "SacrificeFoodUnlessCountered", pay: "Sacrifice a Food", yes: "Sacrifice a Food", amount: 0 };

fn ward_sacrifice_a_food_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_sacrifice_among(g, item, 1, crate::targets::filters::food, &WARD_SACRIFICE_FOOD)
}

/// Ward--Sacrifice a Food (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or ability an opponent controls,
/// counter it unless that player sacrifices a Food." Ygra, Eater of All prints it.
pub const fn ward_sacrifice_a_food(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_sacrifice_a_food_effect, text)
        .ward()
}

/// What ward's "sacrifice a creature" asks the player whose spell or ability targeted, the question on that spell or ability.
static WARD_SACRIFICE_CREATURE: WardWords =
    ward_words! { verb: "SacrificeCreatureUnlessCountered", pay: "Sacrifice a creature", yes: "Sacrifice a creature", amount: 0 };

fn ward_sacrifice_a_creature_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_sacrifice_among(g, item, 1, crate::targets::filters::creature, &WARD_SACRIFICE_CREATURE)
}

/// Ward--Sacrifice a creature (CR 702.21a, 118.12): "Whenever this becomes the target of a spell or ability an opponent controls,
/// counter it unless that player sacrifices a creature." Vein Ripper prints it.
pub const fn ward_sacrifice_a_creature(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_sacrifice_a_creature_effect, text)
        .ward()
}

/// What ward's "sacrifice a permanent with mana value 1 or greater" asks the player whose spell or ability targeted.
static WARD_SACRIFICE_MANA_VALUE: WardWords = ward_words! {
    verb: "SacrificeValuedUnlessCountered", pay: "Sacrifice a permanent with mana value 1 or greater", yes: "Sacrifice one", amount: 0,
};

/// "A permanent with mana value 1 or greater" (CR 202.3): a land, a token that isn't a copy and a face-down permanent have
/// mana value 0 (the rulings of Ulamog's Dreadsire).
fn mana_value_1_or_greater(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.mana_value(id) >= 1
}

fn ward_sacrifice_mana_value_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_sacrifice_among(g, item, 1, mana_value_1_or_greater, &WARD_SACRIFICE_MANA_VALUE)
}

/// Ward--Sacrifice a permanent with mana value 1 or greater (CR 702.21a, 118.12): "Whenever this becomes the target of a
/// spell or ability an opponent controls, counter it unless that player sacrifices a permanent with mana value 1 or
/// greater." Ulamog's Dreadsire prints it.
pub const fn ward_sacrifice_a_permanent_with_mana_value_1_or_greater(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_sacrifice_mana_value_effect, text)
        .ward()
}

/// What ward's "sacrifice a legendary artifact or legendary creature" asks the player whose spell or ability targeted.
static WARD_SACRIFICE_LEGENDARY_ARTIFACT_OR_CREATURE: WardWords = ward_words! {
    verb: "SacrificeLegendaryUnlessCountered", pay: "Sacrifice a legendary artifact or legendary creature", yes: "Sacrifice one", amount: 0,
};

/// "A legendary artifact or legendary creature" (CR 205.4a): a permanent with the legendary supertype that is an artifact, a
/// creature or both, as the layers make it now.
fn legendary_artifact_or_legendary_creature(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let c = q.chars(id);
    c.supertypes.legendary && (c.is(CardType::Artifact) || c.is(CardType::Creature))
}

fn ward_sacrifice_a_legendary_artifact_or_legendary_creature_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ward_sacrifice_among(g, item, 1, legendary_artifact_or_legendary_creature, &WARD_SACRIFICE_LEGENDARY_ARTIFACT_OR_CREATURE)
}

/// Ward--Sacrifice a legendary artifact or legendary creature (CR 702.21a, 118.12): "Whenever this becomes the target of a spell
/// or ability an opponent controls, counter it unless that player sacrifices a legendary artifact or legendary creature." Sauron,
/// the Dark Lord prints it.
pub const fn ward_sacrifice_a_legendary_artifact_or_legendary_creature(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_TARGET, ward_matches), ward_sacrifice_a_legendary_artifact_or_legendary_creature_effect, text)
        .ward()
}

/// "Whenever you cast a spell" (CR 601.2i, 603.2): Paradox Engine, Showdown of the Skalds' chapter III, the emblems of Chandra, Torch of Defiance, Chandra, Chill
/// of Compliance and Jace, Vryn's Prodigy print it.
pub fn you_cast_a_spell(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you cast a kicked spell" (CR 702.33d, 603.2, 601.2i): a spell the ability's controller casts that was kicked, as it was
/// cast (`kicker::spell_was_kicked`). Merfolk Falconer and Risen Riptide print it, and Bloodstone Goblin as "whenever you cast a
/// spell, if that spell was kicked": what was kicked stays so, so there is nothing for that "if" to find changed as the ability
/// resolves (CR 603.4).
pub fn you_cast_a_kicked_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && crate::kicker::spell_was_kicked(q, *spell) => Fired::PLAIN,
        _ => None,
    }
}

pub const YOU_CAST_A_KICKED_SPELL: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_a_kicked_spell);

/// "Whenever you cast a historic spell" (CR 603.2, 601.2i, 700.6): a spell `me`'s controller casts - from any zone; a copy is
/// not cast (CR 707.10) - that is historic as it is on the stack: legendary, an artifact or a Saga. One cast is one trigger,
/// however many of the three it is (CR 603.2c). Jhoira, Weatherlight Captain and Glóin, Dwarf Emissary print it.
pub fn you_cast_a_historic_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && is_historic(q, *spell) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you cast an Aura or Equipment spell" (CR 603.2, 601.2i): a spell its controller casts that is an Aura or an
/// Equipment as it stands on the stack; a copy is not cast (CR 707.10). Armory Paladin and Mister Gutsy print it.
pub fn you_cast_an_aura_or_equipment_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && (q.chars(*spell).has_subtype(Subtype::Aura) || q.chars(*spell).has_subtype(Subtype::Equipment)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub const YOU_CAST_AN_AURA_OR_EQUIPMENT_SPELL: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_an_aura_or_equipment_spell);

/// "Whenever an equipped creature you control attacks" (CR 508.1m, 301.5): the attacking creature, when its controller is you
/// and it is equipped; the attacker is the subject. Swordsman, Sharp Scoundrel and Nazahn, Revered Bladesmith print it.
pub fn equipped_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && crate::attach::is_equipped(q, *attacker) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub const EQUIPPED_CREATURE_YOU_CONTROL_ATTACKS: Trigger = when_asked(EventMask::ATTACKS, equipped_creature_you_control_attacks);

/// "Whenever [a player] plays [a land]" (CR 305.1, 116.2a, 603.2): the land `player` played, for the card to judge what it names
/// of it - where it was played from (`history::land_played_from`), what it is (`Query::chars`). The trigger event is the play
/// (`Event::LandPlayed`), never the land entering (a `ZoneChange`), which is another event and may come out otherwise:
/// - a land whose entering was replaced was played (CR 614.1a, 614.6: only the entering is replaced): Dryad Arbor exiled by
///   Containment Priest. No ruling of a card that prints it speaks of one; the like is a card discarded though a replacement
///   exiles it instead of putting it into the graveyard (CR 702.35a; Rest in Peace's 2018-03-16 ruling). The land is then the
///   object it became there (CR 400.7), not a permanent;
/// - who played it is the player of the event, not who controls the land now: it may enter under another player's control
///   (Gather Specimens);
/// - what stops or multiplies the abilities a permanent entering causes to trigger has no say: "an ability that triggers
///   whenever you play a land won't trigger an additional time" (Ancient Greenwarden's 2020-09-25 ruling), nor does Torpor Orb
///   stop it.
/// A land played as an effect resolves ("you may play that card", CR 608.2g, 305.2a) is played; one an effect puts onto the
/// battlefield is not (CR 305.4). It goes on the stack together with what the land entering triggered (CR 603.3b), and the
/// land is already among its player's `lands_played` this turn (Fastbond). City of Traitors ("another land"), Ghost-Spider and
/// Shadow of the Goblin (from where) ask it for themselves. The `listens` mask is `EventMask::LAND_PLAYED`.
pub fn land_played_by(player: PlayerId, event: &Event) -> Option<ObjectId> {
    match *event {
        Event::LandPlayed { land, player: by, .. } if by == player => Some(land),
        _ => None,
    }
}

/// "Whenever you play a land" (`land_played_by`): played by the ability's controller. Fastbond, The Endstone, Infernal Sovereign
/// and Hidden Stag print it.
pub fn you_play_a_land(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    land_played_by(me.controller, event).and(Fired::PLAIN)
}

/// "Whenever you play a card" (CR 701.18b, 603.2): "to play a card means to play that card as a land or to cast that card as
/// a spell, whichever is appropriate", so a land its controller played (`you_play_a_land`) or a spell they cast
/// (`you_cast_a_spell`) that is a card: a copy of a card cast as a spell is none (CR 108.2, 707.12; the rulings). Recycle and
/// Null Profusion print it exactly.
pub fn you_play_a_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if !q.obj(*spell).is_card() => None,
        _ => you_play_a_land(q, me, event).or_else(|| you_cast_a_spell(q, me, event)),
    }
}

/// "Whenever an opponent plays a land" (`land_played_by`; CR 102.2): played by an opponent of the ability's controller. The
/// trigger is about the player who played it (`StackItem::subject`). Burgeoning, Dirtcowl Wurm and Hidden Stag print it.
pub fn an_opponent_plays_a_land(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LandPlayed { player, .. } if q.state().opponents(me.controller).any(|o| o == *player) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Whenever a player casts a spell from their hand" (CR 603.2, 601.2i, 601.2a): a spell its caster cast from their own hand
/// (`cast_from_your_hand`), not one cast from another zone nor a copy (CR 707.10). The trigger is about the spell
/// (`StackItem::subject`), and the first number of its data is the player who cast it ("that player"). Knowledge Pool and
/// Possibility Storm print it.
pub fn a_player_casts_a_spell_from_their_hand(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if crate::cast_from_your_hand(q, *spell, *player) => {
            Some(Fired { subject: Target::Object(*spell), data: [u32::from(player.0), 0] })
        }
        _ => None,
    }
}

/// "Whenever a player plays a land" (`land_played_by`): any player, the ability's controller included. The trigger is about the
/// player who played it ("that player", `StackItem::subject`). Horn of Greed and Pangosaur print it.
pub fn a_player_plays_a_land(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LandPlayed { player, .. } => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Whenever a player casts a spell" (CR 601.2i, 603.2): any player's spell, the ability's controller's own included; a spell
/// cast, not a copy (CR 707.10). Forgotten Ancient, Desecration Elemental and Kaito, Cunning Infiltrator's emblem print it.
pub fn a_player_casts_a_spell(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    if matches!(event, Event::SpellCast { .. }) { Fired::PLAIN } else { None }
}

pub const A_PLAYER_CASTS_A_SPELL: Trigger = when(EventMask::SPELL_CAST, a_player_casts_a_spell);

/// "Whenever an opponent casts a spell" (CR 603.2, 601.2i): a spell cast, not one copied (CR 707.10), by an opponent of the
/// ability's controller (CR 102.2, so a teammate is not one). The trigger is about the player who cast it ("that player",
/// `StackItem::subject`). Painful Quandary and Taurean Mauler print it.
pub fn an_opponent_casts_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if q.state().opponents(me.controller).any(|o| o == *player) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// A trigger about a spell ("counter it", `StackItem::subject`) that also names the player who cast it ("that player"), fixed as it
/// was cast (CR 603.2, 603.7c): what `effects::counter_that_spell_unless_that_player_pays` reads.
pub(crate) fn about_the_spell_and_its_caster(spell: ObjectId, player: PlayerId) -> Option<Fired> {
    Some(Fired { subject: Target::Object(spell), data: [u32::from(player.0), u32::MAX] })
}

/// "Whenever a player casts a spell, counter it [unless that player ...]" (CR 603.2, 601.2i): any player's spell cast, not one copied
/// (CR 707.10), about the spell and its caster (`about_the_spell_and_its_caster`). Nether Void and Planar Chaos print it.
pub fn a_player_casts_a_spell_about_it(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } => about_the_spell_and_its_caster(spell, player),
        _ => None,
    }
}

/// "Whenever an opponent casts a spell, [do something to] it" (CR 603.2, 601.2i): `an_opponent_casts_a_spell`, about the spell and
/// its caster (`about_the_spell_and_its_caster`). Chancellor of the Annex prints it.
pub fn an_opponent_casts_a_spell_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if q.state().opponents(me.controller).any(|o| o == player) => {
            about_the_spell_and_its_caster(spell, player)
        }
        _ => None,
    }
}

/// "Whenever an opponent casts a noncreature spell" (CR 603.2, 601.2i): `an_opponent_casts_a_spell` of a spell that is not a
/// creature as it stands on the stack, so an artifact creature spell is not one (the 2016-09-20 Kambal ruling). The trigger is
/// about the player who cast it ("that player", `StackItem::subject`). Mystic Remora and Kambal, Consul of Allocation print it.
pub fn an_opponent_casts_a_noncreature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if !q.chars(*spell).is(CardType::Creature) => an_opponent_casts_a_spell(q, me, event),
        _ => None,
    }
}

/// "Whenever an opponent casts a [color] spell" (CR 603.2, 601.2i, 105.2): `an_opponent_casts_a_spell` of a spell that has the
/// color as it stands on the stack once cast, among others or alone. `COLOR` is a `Color` as `u8`, a word of this permanent's own
/// text (CR 612.2). The trigger is about the player who cast it ("that player", `StackItem::subject`). Warmth (red) and
/// Leshrac's Sigil (green) print it.
pub fn an_opponent_casts_a_spell_of_color<const COLOR: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    a_player_casts_a_spell_of_color::<COLOR>(q, me, event)?;
    an_opponent_casts_a_spell(q, me, event)
}

/// "Whenever a player casts a spell, if it's not their turn" (CR 601.2i, 603.2, 603.4): any player's spell cast (not a copy,
/// CR 707.10), the ability's controller included, judged by whose turn it is as it is cast. The condition is the intervening
/// "if" (CR 603.4); a turn cannot change while the ability waits on the stack, so the check as it resolves (CR 603.4) holds
/// whenever the check as it triggers does. The ability is about the player who cast it (`StackItem::subject`, "them"). Adrenaline
/// Jockey and Scytheclaw Raptor print it.
pub fn a_player_casts_a_spell_on_a_turn_not_theirs(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if q.state().turn.active != *player => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Whenever a player casts a spell", for an ability whose effect is about "that player" (CR 601.2i, 603.2): any player's spell,
/// the ability's controller's own included; a spell cast, not a copy (CR 707.10). The trigger is about the player who cast it
/// (`StackItem::subject`). `a_player_casts_a_spell` is the same event for an effect that names nobody. Liesa, Shroud of Dusk,
/// Standstill and Unifying Theory print it.
pub fn a_player_casts_a_spell_about_that_player(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

pub const A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER: Trigger = when(EventMask::SPELL_CAST, a_player_casts_a_spell_about_that_player);

/// "For each of that spell's colors", for an ability `you_cast_a_spell_about_it` put on the stack: the colors the
/// spell has as the ability resolves, or as it last was on the stack if it has left (CR 608.2h), so a spell made another color
/// in the meantime is counted as it now is, and one countered first as it was. Ramos, Dragon Engine and Ancient Cornucopia
/// print it.
pub fn colors_of_that_spell(q: &dyn Query, item: &StackItem) -> u32 {
    match item.subject {
        Target::Object(spell) => q.chars(spell).colors.iter().count() as u32,
        _ => 0,
    }
}

/// "Whenever you cast a spell" (CR 601.2i, 603.2) for an ability that does something with the spell cast: it is the trigger's
/// subject (`Fired::about`), so the copy of "copy it" is of that spell. Flamehold Grappler's delayed ability and Jace Reawakened's
/// print it.
pub fn you_cast_a_spell_about_it(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Whenever you cast a spell with mana value N or greater" (CR 603.2, 601.2i, 202.3): a spell cast, not copied (CR 707.10), by this
/// permanent's controller, with the mana value it has on the stack - the X chosen for it counts (CR 202.3e). Spider Manifestation,
/// Kulrath Mystic and Tanufel Rimespeaker print it with 4 (`YOU_CAST_A_SPELL_WITH_MANA_VALUE_4_OR_GREATER`), Up the Beanstalk with 5.
pub fn you_cast_a_spell_with_mana_value_at_least<const N: u32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.mana_value(*spell) >= N => Fired::PLAIN,
        _ => None,
    }
}

/// "When this [permanent] enters and whenever you cast a spell with mana value N or greater" (CR 603.2, 603.6a): one ability with two
/// events, `this_enters` and `you_cast_a_spell_with_mana_value_at_least`. Flaring Cinder prints it with 4, Up the Beanstalk with 5
/// and Brinelin, the Moon Kraken with 6.
fn this_enters_or_you_cast_a_spell_with_mana_value_at_least<const N: u32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_enters(q, me.source, event).or_else(|| you_cast_a_spell_with_mana_value_at_least::<N>(q, me, event))
}

/// The trigger `this_enters_or_you_cast_a_spell_with_mana_value_at_least` asks: `triggers::enters_or_you_cast_a_spell_with_mana_value_at_least::<5>()`.
pub const fn enters_or_you_cast_a_spell_with_mana_value_at_least<const N: u32>() -> Trigger {
    when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::SPELL_CAST.0), this_enters_or_you_cast_a_spell_with_mana_value_at_least::<N>)
}

/// "Whenever this [permanent] becomes the target of a spell or ability" (CR 603.2, 115.10): the permanent itself becoming a target,
/// of whoever's spell or ability. Phantasmal Image's copy exception and Treacherous Blessing print it.
pub fn this_becomes_the_target(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(id), .. } if *id == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this [permanent] becomes the target of a spell" (CR 603.2, 115.10): of any player's spell, not of an ability. Dream Strix
/// and Labyrinth Guardian print it.
pub fn this_becomes_the_target_of_a_spell(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(id), ability: false, .. } if *id == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this [permanent] becomes the target of a spell", as `this_becomes_the_target_of_a_spell` judges it, but with the
/// targeting spell as the trigger's subject (`Fired::about`), so the effect can act on that spell's controller (CR 603.2, 115.10).
/// Forsaken Wastes and Bonecrusher Giant print it.
pub fn this_becomes_the_target_of_a_spell_about_the_spell(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(id), by, ability: false, .. } if *id == source => {
            Fired::about(Target::Object(*by))
        }
        _ => None,
    }
}

/// "Whenever you cast a colorless spell" (CR 603.2): judged on the spell as it is on the stack, not by its mana cost. Forsaken
/// Monument, Ugin, Eye of the Storms, Kozilek's Sentinel, Nettle Drone and Thought Harvester print it.
pub fn colorless_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).colors.is_empty() => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you cast a colorless spell" (CR 603.2), about the spell cast, so the effect can read it (its mana value, a copy).
/// Echoes of Eternity and Skittering Cicada print it.
pub fn colorless_spell_you_cast_about(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    colorless_spell_you_cast(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    Fired::about(Target::Object(*spell))
}

/// "Whenever you cast a noncreature spell" (CR 603.2): prowess, Displacer Kitten and Dragon's Rage Channeler print it.
pub fn noncreature_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && !q.chars(*spell).is(CardType::Creature) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you cast a noncreature spell, if at least `N` mana was spent to cast it" (CR 603.2, 603.4, 601.2h): the mana
/// spent is the whole of the payment, additional costs too, and is read from the spell's own object as it is cast (a spell
/// cast without spending mana has none). Answered as it triggers; what was spent on the spell does not change afterwards.
/// With 4: Sahagin, The Prima Vista and Ultros, Obnoxious Octopus's first ability; with 8: Ultros's second.
pub fn noncreature_spell_you_cast_with_at_least_mana_spent<const N: u32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.obj(*spell).spent.total() >= N => noncreature_spell_you_cast(q, me, event),
        _ => None,
    }
}

/// "Whenever you cast a noncreature spell, ... that spell's ..." (CR 603.2, 601.2i): the same trigger as
/// `noncreature_spell_you_cast`, with the spell as the ability's subject so the effect can read it ("that spell's mana
/// value"). Chrome Host Seedshark, Shark Typhoon, Thor, God of Thunder and Uncover the Moon-Letters print it.
pub fn noncreature_spell_you_cast_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && !q.chars(*spell).is(CardType::Creature) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Whenever a player casts a [color] spell" (CR 603.2, 601.2i): any player's, this permanent's controller's own included,
/// judged on the spell as it stands on the stack once cast. `COLOR` is a `Color` as `u8`, a word of this permanent's own text
/// (CR 612.2). Kor Firewalker (red) and Ivory Cup (white) print it.
/// It refers to the spell even after it leaves the stack, for choosing damage sources (CR 609.7a).
pub fn a_player_casts_a_spell_of_color<const COLOR: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.chars(*spell).colors.has(q.words(me.source).color(Color::ALL[COLOR as usize])) => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Whenever a player casts a spell of the chosen color" (CR 603.2, 601.2i, 607.2d): a spell any player casts, judged on the spell as
/// it stands on the stack once cast. The subject is the player who cast it ("that player", Curse of Wizardry). Jeweled Torque prints
/// it too.
pub fn a_player_casts_a_spell_of_chosen_color(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if q.state().chosen_color(q.linked_to(me)).is_some_and(|color| q.chars(*spell).colors.has(color)) =>
        {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

/// "Whenever you cast a [color] spell" (CR 603.2, 601.2i): a spell its controller casts, judged on the spell as it stands on the
/// stack once cast. `COLOR` is a `Color` as `u8`, a word of this permanent's own text (CR 612.2). Hydro-Man, Fluid Felon (blue)
/// and Mountain Titan (black) print it.
pub fn you_cast_a_spell_of_color<const COLOR: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).colors.has(q.words(me.source).color(Color::ALL[COLOR as usize])) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you cast a [color] permanent spell" (CR 603.2, 601.2i, 110.4a): `you_cast_a_spell_of_color` of a spell that is a permanent
/// spell too. Defiler of Vigor (green) and Defiler of Flesh (black) print it.
pub fn you_cast_a_permanent_spell_of_color<const COLOR: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && crate::cost_reduction::is_permanent_spell_of_color::<COLOR>(q, me.source, *spell) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you cast a [color] spell or a [subtype] you control enters" (CR 603.2, 601.2i, 603.6a): one triggered ability with two
/// conditions, either a spell of `COLOR` its controller casts (`you_cast_a_spell_of_color`) or a permanent of `SUBTYPE` that enters
/// under its controller's control (`of_subtype_you_control_enters`, the type read through the source's text, CR 612). `COLOR` is a
/// `Color` as `u8`, `SUBTYPE` a `Subtype` as `u16` (`lands::sub`). The `listens` mask is `SPELL_CAST` and `ZONE_CHANGE`. Staff of the
/// Death Magus (black, Swamp), Staff of the Sun Magus (white, Plains), Staff of the Wild Magus (green, Forest) and Staff of the Mind
/// Magus (blue, Island) print it.
pub fn you_cast_a_spell_of_color_or_a_subtype_you_control_enters<const COLOR: u8, const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_cast_a_spell_of_color::<COLOR>(q, me, event).or_else(|| of_subtype_you_control_enters::<SUBTYPE>(q, me, event))
}

/// "Whenever you cast a spell that targets a creature you control" (CR 603.2, 601.2c): a question about the spell as it is
/// cast, whose targets are public from the moment it was announced. One trigger for the spell however many of the creatures it
/// targets (CR 603.2c is about events: one cast is one event). A copy is not cast (CR 707.10), so it sets nothing off; a spell
/// that targets only a creature an opponent controls, a player, or a card elsewhere does not. Ms. Marvel, Kamala Khan, Colleen
/// Wing, Street Samurai and Mockingbird, Ace Agent print it.
pub fn you_cast_a_spell_that_targets_a_creature_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_cast_a_spell_that_targets(q, me, event, |id| {
        crate::targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && q.controller(id) == me.controller
    })
}

pub const YOU_CAST_A_SPELL_THAT_TARGETS_A_CREATURE_YOU_CONTROL: Trigger =
    when_asked(EventMask::SPELL_CAST, you_cast_a_spell_that_targets_a_creature_you_control);

/// "Whenever you cast a spell that targets [an object]" (CR 603.2, 601.2c): a question about the spell as it is cast, whose targets
/// are public from the moment it was announced; `which` says whether a targeted object is one meant. One trigger for the spell
/// however many of them it targets (CR 603.2c is about events: one cast is one event). A copy is not cast (CR 707.10), so it sets
/// nothing off. Legolas, Master Archer ("a creature you don't control") calls it itself.
pub fn you_cast_a_spell_that_targets(q: &dyn Query, me: &Asker, event: &Event, which: impl Fn(ObjectId) -> bool) -> Option<Fired> {
    if let Event::SpellCast { spell, player, .. } = event
        && *player == me.controller
        && let Some(item) = q.state().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == *spell)
        && q.state().targets(item).iter().filter_map(|t| t.object()).any(which)
    {
        Fired::PLAIN
    } else {
        None
    }
}

fn you_cast_a_spell_that_targets_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_cast_a_spell_that_targets(q, me, event, |id| id == me.source)
}

/// "Whenever you cast a spell that targets this creature" (CR 603.2, 601.2c): `you_cast_a_spell_that_targets` with the source among
/// the targets; a spell another player casts does not count. Gnarlback Rhino and Legolas, Master Archer print it.
pub const YOU_CAST_A_SPELL_THAT_TARGETS_THIS: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_a_spell_that_targets_this);

/// "Whenever you cast a spell that targets one or more permanents" (CR 603.2, 601.2c): a question about the spell, whose targets
/// are public from the moment it was announced. A spell that targets only players, or only cards in a graveyard, sets nothing
/// off. The ability is the source's: its controller must be the caster. One trigger for the spell however many permanents it
/// targets (CR 603.2c). Dack Fayden's emblem and Tiller of Flesh print it.
pub fn you_cast_a_spell_that_targets_a_permanent(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == q.controller(source) && !crate::targets::permanents_targeted_as_cast(q, *spell).is_empty() => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

pub const YOU_CAST_A_SPELL_THAT_TARGETS_A_PERMANENT: Trigger = when(EventMask::SPELL_CAST, you_cast_a_spell_that_targets_a_permanent);

/// Repartee (CR 207.2c, an ability word): "Whenever you cast an instant or sorcery spell that targets a creature" (CR 603.2,
/// 601.2c). A question about the spell as it was cast, whose targets are public from the moment they were announced: any of
/// its targets, in whatever mode was chosen, is a creature on the battlefield, whoever controls it. One trigger for the spell
/// however many creatures it targets (CR 603.2c: one cast is one event). A copy an effect makes is not cast (CR 707.10) and
/// sets nothing off, but a copy that is cast (a prepared creature's spell, CR 723, 707.12) is a spell cast and does; a spell
/// that targets only players, cards in a graveyard or other spells does not. The ability has resolved or is gone
/// by the time the spell does, so what the creature later becomes does not matter. Graduation Day, Informed Inkwright, Inkshape
/// Demonstrator, Rehearsed Debater and Stirring Hopesinger print it.
pub fn repartee(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if let Event::SpellCast { spell, player, .. } = event
        && *player == me.controller
        && (q.chars(*spell).is(CardType::Instant) || q.chars(*spell).is(CardType::Sorcery))
        && let Some(item) = q.state().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == *spell)
        && q.state().targets(item).iter().filter_map(|t| t.object()).any(|id| {
            crate::targets::permanent(q, id) && q.chars(id).is(CardType::Creature)
        })
    {
        Fired::PLAIN
    } else {
        None
    }
}

/// Repartee, "whenever you cast an instant or sorcery spell that targets a creature": see `repartee`.
pub const REPARTEE: Trigger = when_asked(EventMask::SPELL_CAST, repartee);

/// "Whenever this creature blocks a creature" (CR 509.1, 603.2): the source is the blocker, and the ability is about the creature it
/// blocks (`StackItem::subject`). One block declaration makes one `Blocks` event per attacker, so a creature blocking two attackers
/// triggers once for each. Use with `when_asked(EventMask::BLOCKS, ..)`. Infernal Medusa, Wall of Dust and Wall of Caltrops print it.
pub fn this_blocks_a_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, attacker, .. } if *blocker == asker.source && q.chars(*attacker).is(CardType::Creature) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Whenever this creature blocks a creature with flying" (CR 509.3b, 702.22h): every `Blocks` event of the source (the attackers of
/// a band it blocks too, `declared: false`) whose attacker is a creature with flying as the block is declared. Skystinger and
/// Woolly Spider print it.
pub fn this_blocks_a_creature_with_flying(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, attacker, .. } if *blocker == source && crate::targets::has_flying_creature(q, *attacker) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this creature blocks a creature with flying" (`this_blocks_a_creature_with_flying`).
pub const THIS_BLOCKS_A_CREATURE_WITH_FLYING: Trigger = when(EventMask::BLOCKS, this_blocks_a_creature_with_flying);

/// A player casts a spell of the given type; capture that spell as the subject (CR 603.2).
/// Bloodbond March checks creatures and Presence of the Master checks enchantments.
pub fn player_casts_spell_of_type(q: &dyn Query, event: &Event, kind: CardType) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.chars(*spell).is(kind) => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Whenever a player casts an instant or sorcery spell" (CR 603.2, 601.2i): any player's, the ability's controller included, read
/// as the spell stands on the stack; a copy is not cast (CR 707.10). The spell is the subject. Niv-Mizzet, Parun and Rod of
/// Absorption print it, and River Song's Diary asks it of a spell cast from a hand.
pub fn player_casts_an_instant_or_sorcery_spell(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    player_casts_spell_of_type(q, event, CardType::Instant).or_else(|| player_casts_spell_of_type(q, event, CardType::Sorcery))
}
pub const INSTANT_OR_SORCERY_SPELL_A_PLAYER_CASTS: Trigger = when(EventMask::SPELL_CAST, player_casts_an_instant_or_sorcery_spell);

/// "Whenever a player casts a noncreature spell" (CR 603.2, 601.2i): any player's, the ability's controller included, read as
/// the spell stands on the stack. The ability is about the player who cast it (`StackItem::subject`). Magebane Lizard and Mai,
/// Scornful Striker print it.
pub fn player_casts_noncreature_spell(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if !q.chars(*spell).is(CardType::Creature) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "Whenever an opponent casts a spell with mana value `N` or less" (CR 601.2i, 603.2, 202.3): a spell cast (not a copy, CR 707.10,
/// and not an ability) by a player other than the source's controller, with the mana value it has on the stack, where an {X} in
/// its cost counts as the X chosen for it (CR 202.3e). The ability is about the player who cast it (`StackItem::subject`, "that
/// player"). Solarium Sentry (2) and Scalding Viper (3) print it.
pub fn opponent_casts_spell_with_mana_value_at_most<const N: u32>(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player != q.controller(source) && q.mana_value(*spell) <= N => {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

pub const A_PLAYER_CASTS_A_NONCREATURE_SPELL: Trigger = when(EventMask::SPELL_CAST, player_casts_noncreature_spell);

/// "Whenever an opponent casts a blue or black spell" (CR 603.2, 601.2i): `an_opponent_casts_a_spell` of a spell that is either color, or
/// both, as it stands on the stack. The colors are words of the source's text (CR 612.2). Mold Adder and Snake Pit print it.
pub fn an_opponent_casts_a_blue_or_black_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    let (colors, words) = (q.chars(*spell).colors, q.words(me.source));
    if colors.has(words.color(Color::Blue)) || colors.has(words.color(Color::Black)) { an_opponent_casts_a_spell(q, me, event) } else { None }
}

/// "Whenever you cast an instant or sorcery spell" (CR 603.2, 601.2i): a spell cast, not one copied (CR 707.10), by this
/// ability's controller, read as it stands on the stack. The spell rides along as the trigger's subject ("that spell").
/// Colorstorm Stallion's opus and Stormchaser's Talent's third level print it.
pub fn you_cast_instant_or_sorcery(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && (q.chars(*spell).is(CardType::Instant) || q.chars(*spell).is(CardType::Sorcery)) =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Whenever you cast an instant or sorcery spell from your hand" (CR 601.2a, 603.2, 109.5): `you_cast_instant_or_sorcery`, of a
/// spell cast from its caster's own hand (`cast_from_your_hand`: not from another player's, CR 400.3), which is still on the stack as
/// the trigger is put there. Goliath Daydreamer, Lilah, Undefeated Slickshot (a multicolored one) and Ojer Pakpatiq, Deepest Epoch
/// (an instant) print it.
pub fn you_cast_an_instant_or_sorcery_from_your_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match you_cast_instant_or_sorcery(q, me, event) {
        Some(fired) if matches!(event, Event::SpellCast { spell, .. } if crate::cast_from_your_hand(q, *spell, me.controller)) => Some(fired),
        _ => None,
    }
}

/// "Whenever you cast a spell from your graveyard" (CR 601.2a, 603.2, 109.5): any spell this ability's controller cast from
/// their own graveyard (`cast_from_your_graveyard`: not from another player's), whatever let them; the spell is the subject.
/// Burning Vengeance, Devoted Grafkeeper, Secrets of the Dead and Thalia's Geistcaller print it.
pub fn you_cast_a_spell_from_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && crate::cast_from_your_graveyard(q, *spell, me.controller) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "[When you next] cast an instant or sorcery spell with mana value `MAX` or less" (CR 202.3, 603.2): `you_cast_instant_or_sorcery`,
/// the spell's mana value read as it stands on the stack once cast, so an X is what was chosen for it (CR 202.3e). Gadwick's First Duel
/// (3) and Dual Strike (4) print it.
pub fn you_cast_an_instant_or_sorcery_with_mana_value_at_most<const MAX: u32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_cast_instant_or_sorcery(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    (q.mana_value(*spell) <= MAX).then_some(fired)
}

/// "Whenever you cast an instant or sorcery spell with mana value `MIN` or greater" (CR 202.3, 603.2): `you_cast_instant_or_sorcery`,
/// the spell's mana value read as it stands on the stack once cast, so an X is what was chosen for it (CR 202.3e). Leitmotif Composer
/// (5) and Mathise, Surge Channeler (3) print it.
pub fn you_cast_an_instant_or_sorcery_with_mana_value_at_least<const MIN: u32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_cast_instant_or_sorcery(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    (q.mana_value(*spell) >= MIN).then_some(fired)
}

/// "Whenever an opponent casts an instant or sorcery spell" (CR 603.2, 601.2i): a spell cast, not one copied (CR 707.10), by a
/// player other than the ability's controller, read as it stands on the stack. The spell rides along as the trigger's subject.
/// Arasta of the Endless Web and Wandering Archaic print it.
pub fn opponent_casts_instant_or_sorcery(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player != me.controller && (q.chars(*spell).is(CardType::Instant) || q.chars(*spell).is(CardType::Sorcery)) =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Whenever an opponent casts a creature spell" (CR 603.2, 601.2i): a spell cast, not one copied (CR 707.10), by a player other
/// than the ability's controller, read as it stands on the stack. The trigger is about the player who cast it ("that player").
/// Sam Kirk, Xenoanthropologist and Soul Barrier print it.
pub fn opponent_casts_creature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player != me.controller && q.chars(*spell).is(CardType::Creature) => {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

/// "When an opponent casts an instant spell" and "an enchantment spell" (CR 603.2, 601.2i, 102.2): a spell cast, not one copied
/// (CR 707.10), by an opponent of the ability's controller, that has one of `TYPES` (a set from `types`) as it stands on the stack.
/// The trigger is about the player who cast it ("that player"). Hidden Gibbons, Hidden Ancients and Hidden Guerrillas ("an artifact
/// spell") print it.
pub fn opponent_casts_a_spell_of_types<const TYPES: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if has_types::<TYPES>(q, *spell) => an_opponent_casts_a_spell(q, me, event),
        _ => None,
    }
}

/// "Whenever you cast a spell from exile" (CR 601.2a, 603.2): the spell's controller is the ability's controller and the zone
/// it was cast from, recorded on it, is exile. Appa, Steadfast Guardian and Quintorius Kand print it.
pub fn you_cast_a_spell_from_exile(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.obj(*spell).cast_from == Some(ZoneKind::Exile) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you play a land from exile or cast a spell from exile" (CR 305.1, 601.2a, 603.2, 701.18a): a spell its controller
/// cast from exile (a copy cast from exile counts), or a land they played (`land_played_by`) from exile. Ghost-Spider (Gwen
/// Stacy) prints it; Klaw, Master of Sound's "play a card from exile" is this without the copies.
pub fn you_play_a_land_or_cast_a_spell_from_exile(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match land_played_by(me.controller, event) {
        Some(land) if crate::history::land_played_from(q, land).is_some_and(|from| from.is(ZoneKind::Exile)) => Fired::PLAIN,
        _ => you_cast_a_spell_from_exile(q, me, event),
    }
}
pub const YOU_PLAY_A_LAND_OR_CAST_A_SPELL_FROM_EXILE: Trigger =
    when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), you_play_a_land_or_cast_a_spell_from_exile);

/// "Whenever you cast a spell from anywhere other than your hand" (CR 601.2, 603.2, 109.5): a spell its controller cast from
/// anywhere but their own hand (`cast_from_outside_your_hand`), another player's hand among those places (CR 400.3). The trigger
/// is about that spell. Spider-Verse and Kellan, the Kid print it.
pub fn you_cast_a_spell_from_outside_your_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && crate::cast_from_outside_your_hand(q, *spell, me.controller) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

fn prowess_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::pump(g, item.object, item.object, 1, 1);
    Ok(())
}

/// Prowess (CR 702.108a): "Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn", as a
/// real triggered ability. The Otter token of Stormchaser's Talent and the Monk token of Cori-Steel Cutter carry it.
pub const PROWESS: AbilityDef = triggered(when_asked(EventMask::SPELL_CAST, noncreature_spell_you_cast), prowess_pump, "Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)");

/// The instant or sorcery spell `player` cast or copied, if this event is one (CR 601.2i, 707.10): magecraft's trigger event,
/// and what Veyran, Voice of Duality's "you casting or copying an instant or sorcery spell" names. A copy of a spell is not
/// cast (CR 707.10), and a copy of a card that is no spell on the stack is not "copying a spell", so only a copy on the stack
/// counts. The spell is read as it is on the stack.
pub fn instant_or_sorcery_cast_or_copied(q: &dyn Query, event: &Event) -> Option<(ObjectId, PlayerId)> {
    let (spell, player) = match *event {
        Event::SpellCast { spell, player, .. } => (spell, player),
        Event::Copied { copy, player, .. } if q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == copy) => (copy, player),
        _ => return None,
    };
    let c = q.chars(spell);
    (c.is(CardType::Instant) || c.is(CardType::Sorcery)).then_some((spell, player))
}

/// Magecraft (CR 207.2c, an ability word): "Whenever you cast or copy an instant or sorcery spell", one ability that triggers
/// on either. Witherbloom Apprentice, Sedgemoor Witch and Veyran, Voice of Duality print it.
pub fn you_cast_or_copy_instant_or_sorcery(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match instant_or_sorcery_cast_or_copied(q, event) {
        Some((_, player)) if player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you copy a spell" (CR 707.10, 603.2): a copy of a spell put on the stack under this ability's controller, once for
/// each copy. A copy of a card or of a permanent is no spell on the stack, and a spell cast is not a copy. Its `listens` mask is
/// `COPIED`. The Twelfth Doctor and Parnesse, the Subtle Brush print it.
pub fn you_copy_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Copied { copy, player, .. } if player == me.controller && q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == copy) => Fired::PLAIN,
        _ => None,
    }
}

/// "When this permanent enters or dies" (CR 603.2, 603.6a, 603.10a): one triggered ability with two conditions, either its own
/// entering the battlefield or its own death, looked back on as it last existed on the battlefield. Lys Alana Informant and
/// Thawbringer print it. The `listens` mask is `ZONE_CHANGE`.
pub fn this_enters_or_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_enters(q, source, event).or_else(|| this_dies(q, source, event))
}

/// "When this is put into a graveyard from the battlefield" (CR 700.4 for a creature: "dies"), looked back on: the
/// ability is the object's as it last existed there (CR 603.10a).
pub fn this_dies(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. } if *old == source && from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "When this dies or is put into exile from the battlefield" (CR 700.4, 603.10a): this permanent moving from the battlefield to
/// a graveyard or to exile, looked back on as it last existed on the battlefield. God-Eternal Rhonas, God-Eternal Oketra and
/// Ilharg, the Raze-Boar print it.
pub fn this_dies_or_is_exiled(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if *old == source && from.is(ZoneKind::Battlefield) && (to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents
/// from the battlefield" (CR 603.2c, 609.1): cards from your hand whatever put them there, and permanents, tokens included and
/// whoever controlled them, by the effect of a spell or ability of yours - not as a cost is paid. For `.once_per_batch()`, whose
/// "that many" is the exiled objects. A permanent of several cards is one (CR 731.3). Ranar the Ever-Watchful and Hero of
/// Bretagard print it.
pub fn cards_from_your_hand_or_permanents_by_you_exiled(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, part: false, .. } if to.is(ZoneKind::Exile) => {
            let you = q.controller(source);
            let from_your_hand = *from == Zone::hand(you);
            if from_your_hand || (from.is(ZoneKind::Battlefield) && q.effect_controller() == Some(you)) {
                Fired::about(Target::Object(*new))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// "Whenever a creature dealt damage by this [creature] this turn dies" (CR 603.2, 603.10a): a creature that was dealt damage
/// (more than 0) this turn by the ability's source dies, the creature its subject. Sengir Vampire, Axelrod Gunnarson and
/// Predator Ooze print it.
pub fn creature_dealt_damage_by_this_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, from, to, .. } = event else { return None };
    if from.is(ZoneKind::Battlefield)
        && to.is(ZoneKind::Graveyard)
        && q.chars(*old).is(CardType::Creature)
        && crate::history::was_dealt_damage_by_this_turn(q.history(), *old, me.source)
    {
        return Fired::about(Target::Object(*old));
    }
    None
}

/// "When this creature dies during combat" (CR 506.1, 700.4): `this_dies`, in any step of a combat phase, whatever put it into the
/// graveyard. Cathedral Membrane and Mongrel Pack print it.
pub fn this_dies_during_combat(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    if !crate::combat::during_combat(q) {
        return None;
    }
    this_dies(q, source, event)
}

/// The creature `source` was attached to when it died: "When enchanted creature dies" / "Whenever equipped creature dies"
/// (CR 700.4, 603.6c, 603.10a), judged on the board as it was before the event (CR 704.5n has unattached it from the
/// corpse by the time anything downstream asks), a creature as it last was there. Returns the old object and the card it
/// became (CR 400.7).
fn attached_creature_that_died(q: &dyn Query, source: ObjectId, event: &Event) -> Option<(ObjectId, ObjectId)> {
    match event {
        Event::ZoneChange { old, new, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && to.is(ZoneKind::Graveyard)
                && q.obj(source).attached_to == Some(*old)
                && q.chars(*old).is(CardType::Creature) =>
        {
            Some((*old, *new))
        }
        _ => None,
    }
}

/// "When enchanted creature dies" / "Whenever equipped creature dies", the ability about nothing. Skullclamp and
/// Transmogrant's Crown print it.
pub fn attached_creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    attached_creature_that_died(q, source, event).and(Fired::PLAIN)
}

/// `attached_creature_dies` for an ability about the creature as it last existed on the battlefield (`StackItem::subject`,
/// CR 608.2h): its toughness, its types, its controller. Heirloom Blade and Creature Bond print it.
pub fn attached_creature_dies_about_it(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    attached_creature_that_died(q, source, event).and_then(|(old, _)| Fired::about(Target::Object(old)))
}

/// "Whenever equipped creature dies, if it was a Human" (CR 603.4, 603.10a): the creature is read as it last existed on the
/// battlefield, and "Human" through the words of the Equipment's text (CR 612.2). Avacyn's Collar and Slayer's Plate print it.
pub fn attached_human_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    attached_creature_dies(q, source, event).filter(|_| q.chars(*old).has_subtype(q.words(source).subtype(Subtype::Human)))
}
pub const ATTACHED_HUMAN_DIES: Trigger = when(EventMask::ZONE_CHANGE, attached_human_dies);

/// "When enchanted permanent is put into a graveyard", for a permanent of any type, a land included (CR 603.6c, 603.10a).
/// Only the Aura's host leaving the battlefield counts; the host's card types are not asked. Genju of the Cedars, the Fens,
/// the Fields and the Falls print it: each returns itself from the graveyard to the hand.
pub fn attached_permanent_put_into_graveyard(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.obj(source).attached_to == Some(*old) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// `attached_permanent_put_into_graveyard` as the trigger of an Aura (CR 603.6c): Genju of the Cedars, the Fens, the Fields and the
/// Falls print it.
pub const ATTACHED_PERMANENT_PUT_INTO_GRAVEYARD: Trigger = when(EventMask::ZONE_CHANGE, attached_permanent_put_into_graveyard);

/// "When this leaves the battlefield" (CR 603.6c, 603.10a), looked back on whichever zone it goes to. Animate Dead and
/// Cryogen Relic print it.
pub fn this_leaves(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. } if *old == source && from.is(ZoneKind::Battlefield) => Fired::PLAIN,
        _ => None,
    }
}

/// "When you lose control of [this permanent]" (CR 603.2): another player gained control of it (CR 613.1b) - a
/// control-changing effect began to apply or ended - or it left the battlefield while you controlled it, whatever the
/// reason (Khârn the Betrayer's and Gustha's Scepter's rulings: "when it leaves the battlefield or another player gains
/// control of it"). "You" is the asker's controller: for a delayed ability, the player whose spell made it (CR 603.7d).
/// Stolen Uniform ("when you lose control of that Equipment this turn"), Seraph and Gustha's Scepter print it.
pub fn you_lose_control_of_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ControlChanged { permanent, from, controller }
            if *permanent == me.source && *from == me.controller && *controller != me.controller =>
        {
            Fired::PLAIN
        }
        Event::ZoneChange { old, from, .. }
            if *old == me.source && from.is(ZoneKind::Battlefield) && q.controller(*old) == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "At the beginning of your [step]" (CR 503.1a, 603.2): `step` began on its controller's turn.
fn your_step(q: &dyn Query, me: &Asker, event: &Event, step: Step) -> Option<Fired> {
    match event {
        Event::StepBegan { step: began } if *began == step && q.state().turn.active == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you draw your second card each turn" (CR 121.2, 603.2c): the draw of a card by the controller when exactly one
/// card was drawn by them earlier this turn (the history holds the draws before the one being matched), in any step. Raven
/// Eagle and Tiger-Seal print it.
pub fn you_draw_your_second_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if *player == me.controller && crate::history::drawn_this_turn(q, *player) == 1 => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you draw your third card each turn" (CR 121.2, 603.2c): as `you_draw_your_second_card`, with two cards drawn by the
/// controller earlier this turn. Mindless Conscription and Tamiyo, Inquisitive Student print it.
pub fn you_draw_your_third_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if *player == me.controller && crate::history::drawn_this_turn(q, *player) == 2 => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever an opponent draws their second card each turn" (CR 121.1, 603.2): the draw of a card by an opponent of the
/// source's controller when exactly one card was drawn by them earlier this turn (the history holds the draws before the one
/// being matched), in any step: once for each opponent, since each has a second card of their own. Faerie Mastermind and
/// Gleaming Splendor print it.
pub fn an_opponent_draws_their_second_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match crate::history::second_card_drawn_this_turn(q, event) {
        Some(player) if player != me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a player draws their second card each turn" (CR 121.2, 603.2): any player's, the source's controller included, in any
/// step; the trigger is about that player (`StackItem::subject`, "that player"). Ian Malcolm, Chaotician and King T'Challa print it.
pub fn a_player_draws_their_second_card(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    Fired::about(Target::Player(crate::history::second_card_drawn_this_turn(q, event)?))
}

/// "At the beginning of your upkeep" (CR 503.1a). Dark Confidant and Court of Garenbrig print it.
pub fn your_upkeep(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_step(q, me, event, Step::Upkeep)
}

/// "When this enters and at the beginning of your upkeep" (CR 603.2, 603.6a): one ability with two events. Obsessive Pursuit,
/// Gathering Stone and Deep Space 9 print it.
pub fn this_enters_or_your_upkeep(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_enters(q, me.source, event).or_else(|| your_upkeep(q, me, event))
}

/// "When this enters and at the beginning of your first main phase" (CR 603.2, 603.6a): one ability with two events. Crack in Time and
/// Võx, Child of the Collective print it.
pub fn this_enters_or_your_first_main_phase(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_enters(q, me.source, event).or_else(|| your_first_main_phase(q, me, event))
}

/// "At the beginning of your draw step" (CR 504.1, 603.2). Mana Vault and Bandit's Talent print it.
pub fn your_draw_step(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_step(q, me, event, Step::Draw)
}

/// "At the beginning of each opponent's draw step" (CR 504.1, 603.2): the draw step began on another player's turn. The ability is
/// about that player, as `each_opponents_upkeep`'s is. Malignant Growth and The Theorist, Jace Beleren print it, and Well of Ideas
/// as "each other player's draw step".
pub fn each_opponents_draw_step(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::Draw } if q.state().turn.active != me.controller => Fired::about(Target::Player(q.state().turn.active)),
        _ => None,
    }
}

/// "At the beginning of each opponent's upkeep" (CR 503.1a, 603.2): the upkeep began on another player's turn. The ability
/// is about that player (`StackItem::subject`, "that player"), fixed as it triggers. Abhorrent Oculus, White Plume Adventurer,
/// Lorehold, the Historian, Psychic Allergy, Bandit's Talent (at level 2) and Sheoldred, Whispering One print it.
pub fn each_opponents_upkeep(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::Upkeep } if q.state().turn.active != me.controller => Fired::about(Target::Player(q.state().turn.active)),
        _ => None,
    }
}

/// "At the beginning of each opponent's end step" (CR 513.1, 603.2): an end step began on an opponent's turn. The ability is about
/// that player (`StackItem::subject`, "that player"), fixed as it triggers. Predatory Advantage and Archfiend of Depravity print it.
pub fn each_opponents_end_step(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let active = q.state().turn.active;
    match event {
        Event::StepBegan { step: Step::End } if q.state().opponents(me.controller).any(|o| o == active) => Fired::about(Target::Player(active)),
        _ => None,
    }
}

/// "At the beginning of the chosen player's upkeep" (CR 603.2, 503.1a): the upkeep of the player this ability's source chose as it
/// entered (CR 614.12a); the trigger is about that player. Black Vise and The Rack print it.
pub fn chosen_players_upkeep(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let active = q.state().turn.active;
    match event {
        Event::StepBegan { step: Step::Upkeep } if q.state().chosen_player(q.linked_to(me)) == Some(active) => {
            Fired::about(Target::Player(active))
        }
        _ => None,
    }
}

/// "At the beginning of enchanted player's [step], that player ..." (CR 503.1a, 504.1, 513.1, 303.4): `step` began in the turn of the
/// player this Aura is attached to, who is the ability's subject. Curse of Obsession prints it of the draw step and the end step.
pub fn enchanted_players_step(q: &dyn Query, source: ObjectId, event: &Event, step: Step) -> Option<Fired> {
    each_players_step(q, event, step).filter(|_| q.obj(source).attached_player == Some(q.state().turn.active))
}

/// "At the beginning of enchanted player's upkeep" (CR 503.1a): `enchanted_players_step` for the upkeep. Curse of Thirst, Cruel Reality
/// and Torment of Scarabs print it.
pub const ENCHANTED_PLAYERS_UPKEEP: Trigger =
    when(EventMask::STEP_BEGAN, |q, source, event| enchanted_players_step(q, source, event, Step::Upkeep));

/// "Whenever enchanted player draws a card" (CR 121.2, 603.2c): each card the player this Aura is attached to draws, that player the
/// trigger's subject. Curse of Fool's Wisdom and Psychic Possession ("enchanted opponent") print it.
pub const ENCHANTED_PLAYER_DRAWS_A_CARD: Trigger = when_asked(EventMask::DREW, |q, me, event| match event {
    Event::Drew { player, .. } if q.obj(me.source).attached_player == Some(*player) => Fired::about(Target::Player(*player)),
    _ => None,
});

/// "Whenever a [kind] enchanted player controls enters" (CR 603.6a, 303.4): a permanent of the card type `kind` entered under the
/// control of the player this Aura is attached to, who is the ability's subject ("that player"). Curse of the Restless Dead (a land)
/// and Trespasser's Curse (a creature) print it.
pub fn permanent_enchanted_player_controls_enters(q: &dyn Query, source: ObjectId, event: &Event, kind: CardType) -> Option<Fired> {
    let enchanted = q.obj(source).attached_player?;
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.controller(*new) == enchanted && q.chars(*new).is(kind) => {
            Fired::about(Target::Player(enchanted))
        }
        _ => None,
    }
}

/// "At the beginning of your first main phase" or, as older cards say it, "your precombat main phase" (CR 505.1a: only the
/// first main phase of a turn is the precombat one). Coalition Relic and both faces of Ashling, Rekindled print it.
pub fn your_first_main_phase(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_step(q, me, event, Step::PrecombatMain)
}

/// "At the beginning of your second main phase" (CR 505.1a, 603.2): of a turn of the controller's, the main phase before which
/// exactly one other began this turn (the history holds the steps before the one being matched). A third, which an effect added
/// (Aggravated Assault, CR 500.8), is a postcombat main phase and not the second one. Fireglass Mentor, Kona, Rescue Beastie and
/// Lost Monarch of Ifnir print it.
pub fn your_second_main_phase(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = each_of_your_postcombat_main_phases(q, me, event)?;
    let before = q.history().this_turn().iter().filter(|r| matches!(r.event, Event::StepBegan { step } if step.is_main())).count();
    (before == 1).then_some(fired)
}

/// "At the beginning of each of your postcombat main phases" (CR 505.1a, 603.2): every main phase but the first of a turn of the
/// controller's, one an effect added included. Neheb, the Eternal prints it.
pub fn each_of_your_postcombat_main_phases(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_step(q, me, event, Step::PostcombatMain)
}

/// "At the beginning of your next main phase" (CR 505.1, 603.7b), the event of a delayed ability that triggers once: any main phase
/// of a turn of the controller's, precombat or postcombat, one an effect added included. Pygmy Hippo prints it.
pub fn each_of_your_main_phases(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_step(q, me, event, Step::PrecombatMain).or_else(|| your_step(q, me, event, Step::PostcombatMain))
}

/// "At the beginning of combat on your turn" (CR 507.1). Luminarch Aspirant and Ouroboroid print it.
pub fn beginning_of_your_combat(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_step(q, me, event, Step::BeginCombat)
}

/// "At the beginning of your end step" (CR 513.1). Dawn of a New Age and Feywild Caretaker print it.
pub fn your_end_step(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_step(q, me, event, Step::End)
}

/// "At the beginning of each end step" (CR 513.1, 603.2): any player's end step began. Gau, Feral Youth and Octomancer print it.
pub fn each_end_step(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::End } => Fired::PLAIN,
        _ => None,
    }
}

/// "At the beginning of each combat" / "at the beginning of the next combat this turn" (CR 507.1, 603.2, 603.7b): any player's
/// beginning of combat step began, of any combat phase of the turn. Reverberating Summons, The Wrath of Khan (its delayed ability)
/// and Feral Encounter print it.
pub fn each_beginning_of_combat(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::BeginCombat } => Fired::PLAIN,
        _ => None,
    }
}

/// The upkeep of the controller of the permanent the source enchants. "Enchanted [permanent]" is a permanent on the
/// battlefield (CR 109.2, 303.4m): an Aura left attached to a card in a graveyard (Dance of the Dead's enters ability
/// countered) enchants no permanent, and the card's owner, its controller by CR 108.4a, is no enchanted permanent's controller.
fn enchanted_controllers_upkeep(q: &dyn Query, source: ObjectId, event: &Event) -> Option<(ObjectId, PlayerId)> {
    match event {
        Event::StepBegan { step: Step::Upkeep } => {
            let host = q.obj(source).attached_to.filter(|&host| q.is_on_battlefield(host))?;
            let active = q.state().turn.active;
            (q.controller(host) == active).then_some((host, active))
        }
        _ => None,
    }
}

/// The upkeep of the enchanted permanent's controller (CR 503.1a, 303.4), with that player as the subject. Super Intelligence
/// enchants a creature, Cursed Land a land, and Warp Artifact an artifact; the enchant ability restricts the host.
pub fn enchanted_permanents_controllers_upkeep(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let (_, player) = enchanted_controllers_upkeep(q, source, event)?;
    Fired::about(Target::Player(player))
}

/// The same upkeep with the enchanted host as subject and the upkeep player frozen in data[0]. Paralyze and the shared
/// enchanted-permanent upkeep-damage recipe use this contract even if control or attachment changes before resolution.
pub fn enchanted_permanents_controllers_upkeep_host(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let (host, player) = enchanted_controllers_upkeep(q, source, event)?;
    Some(Fired { subject: Target::Object(host), data: [u32::from(player.0), 0] })
}

/// "At the beginning of each upkeep" (CR 503.1a): any player's upkeep step began. Command the Stage and Ginger, Queen of
/// Sweets print it.
pub fn each_upkeep(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::Upkeep } => Fired::PLAIN,
        _ => None,
    }
}

/// "At the beginning of each player's [step], that player ..." (CR 503.1a, 603.2): `step` began, in any player's turn; the
/// ability is about the player whose turn it is (`StackItem::subject`), fixed as it triggers. Belbe, Corrupted Observer asks it
/// of each postcombat main phase (CR 505.1a).
pub fn each_players_step(q: &dyn Query, event: &Event, step: Step) -> Option<Fired> {
    match event {
        Event::StepBegan { step: began } if *began == step => Fired::about(Target::Player(q.state().turn.active)),
        _ => None,
    }
}

/// "At the beginning of each player's upkeep, that player ..." (CR 503.1a): as `each_upkeep`, but the ability is about the player
/// whose upkeep it is (`StackItem::subject`), fixed as it triggers. Oath of Druids and Doom Foretold print it.
pub fn each_players_upkeep(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    each_players_step(q, event, Step::Upkeep)
}

/// "At the beginning of each player's draw step, that player ..." (CR 504.1, 603.2), about the player whose draw step it is.
/// Mornsong Aria prints it.
pub fn each_players_draw_step(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    each_players_step(q, event, Step::Draw)
}

/// "At the beginning of each player's end step, that player ..." (CR 513.1, 603.2), about the player whose end step it is.
/// Fevered Visions prints it.
pub fn each_players_end_step(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    each_players_step(q, event, Step::End)
}

/// "At the beginning of combat on each player's turn, that player ..." (CR 507.1, 603.2), about the player whose beginning of
/// combat step it is. Peace in Our Time prints it.
pub fn each_players_beginning_of_combat(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    each_players_step(q, event, Step::BeginCombat)
}

/// "At the beginning of combat on each opponent's turn" (CR 507.1, 603.2), about the opponent whose beginning of combat step it is
/// ("that player"), fixed as it triggers. Sentinel of the Eternal Watch, Champions of Minas Tirith and Fight or Flight print it.
pub fn each_opponents_beginning_of_combat(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    each_players_beginning_of_combat(q, me.source, event)
        .filter(|fired| q.state().opponents(me.controller).any(|o| fired.subject == Target::Player(o)))
}

/// "At the beginning of each player's first main phase, that player ..." (CR 505.1a, 603.2), about the player whose precombat
/// main phase it is. Cheering Crowd prints it.
pub fn each_players_first_main_phase(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    each_players_step(q, event, Step::PrecombatMain)
}

/// "At end of combat" (CR 511.2): it triggers as the end of combat step begins, in any player's turn - each combat phase's,
/// where a turn has more than one. Kytheon, Hero of Akros, Clockwork Avian and Kjeldoran Frostbeast print it.
pub fn end_of_combat(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::EndOfCombat } => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a creature you control enters" (CR 603.6a): any creature, this one included, under your control as it
/// entered. Aura Shards and Warleader's Call print it.
pub fn creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.chars(*new).is(CardType::Creature) =>
        {
            // The trigger is about the creature that entered (CR 603.6a): "that creature" is its subject, as `another_`'s is.
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "... a creature you control [enters], if [it] entered from a graveyard or was cast from a graveyard" (CR 603.6a, 601.2a, 400.7):
/// `creature_you_control_enters` of one that moved to the battlefield from a graveyard, or that was the spell cast from one - a
/// permanent spell enters from the stack, and the history's cast record of that spell says where it was cast from. With
/// `.once_per_batch()` it is "one or more creatures ... if one or more of them". Celes, Rune Knight and Kotis, Sibsig Champion print it.
pub fn creature_you_control_enters_from_or_cast_from_a_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, from, .. } = event else { return None };
    let fired = creature_you_control_enters(q, me, event)?;
    (from.is(ZoneKind::Graveyard) || crate::history::cast_from_graveyard(q.history(), *old).is_some()).then_some(fired)
}

/// "Whenever a face-down creature you control enters" (CR 603.6a, 708.3, 708.4): a creature that entered face down under your control -
/// cast face down, manifested, cloaked, or put there by an effect - read from the event recorded with its move; one put there face down as
/// something else (Yedora's Forest land) is no creature. The trigger is about it (`when_asked` with `EventMask::ENTERED_FACE_DOWN`).
/// Kadena, Slinking Sorcerer and Trail of Mystery print it.
pub fn face_down_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::EnteredFaceDown { permanent, controller, .. } if *controller == me.controller && q.chars(*permanent).is(CardType::Creature) => {
            Fired::about(Target::Object(*permanent))
        }
        _ => None,
    }
}

/// "Whenever a creature you control with power `N` or greater enters" (CR 603.6a): any creature, this one included, under your
/// control as it entered, whose power as it entered is `N` or more - the static abilities that apply to it and the counters it
/// entered with count, and a spell or ability that raises its power after it entered does not (the 2019-05-03 ruling on Kiora,
/// Behemoth Beckoner, the 2025-10-02 ruling on Elemental Bond). Garruk, Curse Breaker and Kiora, Behemoth Beckoner print it with
/// 4 (`CREATURE_WITH_POWER_FOUR_OR_MORE_YOU_CONTROL_ENTERS`), Elemental Bond with 3.
pub fn creature_you_control_with_power_at_least_enters<const N: i32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    if q.chars(*new).power.is_some_and(|p| p >= N) { Fired::PLAIN } else { None }
}

/// "Whenever a creature you control with mana value `N` or greater enters" (CR 603.6a): any creature, this one included, under your
/// control as it entered, its mana value judged as it is on the battlefield (X is 0, CR 107.3; a token copy has the copied card's,
/// CR 707.2). The entering creature is the trigger's subject, "it". Doc Ock's Tentacles prints it with 5 and Faramir, Steward of
/// Gondor with 4 (its legendary check is Faramir's own).
pub fn creature_you_control_with_mana_value_at_least<const N: u32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    (q.mana_value(creature) >= N).then_some(fired)
}

/// "Whenever another creature you control with power `MIN` or greater and `MAX` or less enters" (CR 603.6a): a creature other than this
/// permanent, under your control as it entered, whose power as it is on the battlefield is within the bounds (inclusive). The static
/// abilities that apply to it, the counters it entered with and what it entered as a copy of all count, and once triggered a later
/// change to its power does not matter (the rulings on Mentor of the Meek). "Power 4 or greater" is `<4, { i32::MAX }>`, "power 2 or
/// less" `<{ i32::MIN }, 2>`. Outcaster Trailblazer (4 or greater) and Mentor of the Meek (2 or less) print it.
pub fn another_creature_you_control_with_power_between_enters<const MIN: i32, const MAX: i32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = another_creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    q.chars(creature).power.is_some_and(|p| (MIN..=MAX).contains(&p)).then_some(fired)
}

/// "Whenever a legendary creature you control enters" (CR 603.6a): any legendary creature, this one included, under your
/// control as it entered. The entering creature is the trigger's subject, "it". The Irencrag,
/// Tinybones Joins Up, Kellan Joins Up, Crown of Gondor and Hero's Blade print it.
pub fn legendary_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && {
            let c = q.chars(*new);
            c.is(CardType::Creature) && c.supertypes.legendary
        } =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a [subtype] you control enters" (CR 603.6a), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): a permanent under your
/// control as it entered that has that subtype, this one included if it does, the type read through the words of the source's
/// text (CR 612). Last Light of Durin's Day, Valakut, the Molten Pinnacle and Koth, Fire of Resistance's emblem print it, for
/// Mountains, and Sarkhan, Dragon Ascendant and Roiling Dragonstorm (`DRAGON_YOU_CONTROL_ENTERS`) for Dragons. The trigger is about the permanent
/// that entered (`StackItem::subject`), which Kolodin, Triumph Caster's Mount and Vehicle abilities act on.
pub fn of_subtype_you_control_enters<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.chars(*new).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a [subtype] you control is turned face up" (CR 708.8, 603.6a), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): a
/// permanent its source's controller controls as it is turned up, whoever turns it, that has that subtype once face up (a
/// face-down permanent has no subtypes, CR 708.2), the type read through the words of the source's text (CR 612). The trigger
/// is about that permanent (`StackItem::subject`). Case of the Pilfered Proof and Perimeter Enforcer print it, for Detectives,
/// each beside an "enters" trigger (`when_asked` with `EventMask::TURNED_FACE_UP`).
pub fn of_subtype_you_control_turned_face_up<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::TurnedFaceUp { permanent, .. }
            if q.controller(*permanent) == me.controller && q.chars(*permanent).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Fired::about(Target::Object(*permanent))
        }
        _ => None,
    }
}

/// "Whenever a permanent you control is turned face up" (CR 708.8, 603.2): a permanent its source's controller controls as it is
/// turned up, whoever turns it and whatever turns it up - its mana cost or morph cost (CR 116.2b) or an effect; one that enters
/// face up, or is exiled and returns, is not turned face up. The trigger is about that permanent (`StackItem::subject`). Mastery
/// of the Unseen and Temur War Shaman print it.
pub fn permanent_you_control_turned_face_up(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::TurnedFaceUp { permanent, .. } if q.controller(*permanent) == me.controller => Fired::about(Target::Object(*permanent)),
        _ => None,
    }
}

/// "Whenever this creature or another creature you control is turned face up" (CR 116.2b, 708.8, 603.2, 700.7): one trigger for each
/// creature turned face up while the source's controller controls it, whoever turned it up, about that creature
/// (`StackItem::subject`); and this permanent whatever it is as it is turned up (enchanted by Swift Reconfiguration, a noncreature
/// Vehicle). A face-down source has no abilities, so it triggers only from the turning up of itself. Pyrotechnic Performer and Pine
/// Walker print it.
pub fn this_or_another_creature_you_control_turned_face_up(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    permanent_you_control_turned_face_up(q, me, event).filter(|fired| {
        matches!(fired.subject, Target::Object(id) if Which::ThisOrAnother.admits(me.source, id, || q.chars(id).is(CardType::Creature)))
    })
}

/// "Whenever [this permanent] or another [subtype] you control enters" (CR 603.6a, 201.5): this permanent, whatever it is as it
/// enters (the name is the object, not its types), or another permanent under your control as it entered that has that subtype,
/// a token too, the type read through the words of the source's text (CR 612). `SUBTYPE` is a `Subtype` as `u16`
/// (`lands::sub`). The trigger is about the permanent that entered (`StackItem::subject`): "that creature" of Pantlaza,
/// Sun-Favored, "it" of Scourge of Valkas. Genghis Frog (Mutants) and Balin, Loremaster (Dwarves) print it too.
pub fn this_or_another_of_subtype_you_control_enters<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && Which::ThisOrAnother.admits(me.source, *new, || {
                    q.controller(*new) == me.controller && q.chars(*new).has_subtype(crate::lands::word(q, me.source, SUBTYPE))
                }) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever this [permanent] or another [types] you control enters" (CR 603.6a, 700.7), `TYPES` a set from `types`: this
/// permanent, whatever it is as it enters, or another permanent of those types under your control as it entered. The trigger is
/// about the permanent that entered (`StackItem::subject`). Proctor of Potential and Clement, the Worrywort (creatures), Pactdoll
/// Terror, Dowsing Device and Kappa Cannoneer (artifacts), Haliya, Guided by Light (creatures or artifacts), Field of the Dead (lands)
/// and the constellation cards, Eidolon of Blossoms and Grim Guardian among them (enchantments), print it.
pub fn this_or_another_of_types_you_control_enters<const TYPES: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && Which::ThisOrAnother.admits(me.source, *new, || q.controller(*new) == me.controller && has_types::<TYPES>(q, *new)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a [kind] you control enters tapped" (CR 603.6a, 614.12): a permanent `of_kind` admits, under your control as it entered,
/// this one and those entering beside it included. It is judged as it exists immediately after the event (CR 603.10), before
/// anything can tap or untap it, so it is tapped now only if it entered tapped: one tapped afterwards never triggers it. The trigger
/// is about that permanent (`StackItem::subject`). Amulet of Vigor (any permanent) and Tiller Engine (a land) print it.
pub fn entering_tapped_under_your_control(q: &dyn Query, me: &Asker, event: &Event, of_kind: impl FnOnce(&dyn Query, ObjectId) -> bool) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.obj(*new).tapped && of_kind(q, *new) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever another nontoken [subtype] you control enters" (CR 603.6a), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): a permanent
/// other than this one, a card and not a token, under your control as it entered, that has that subtype, the type read through the
/// words of the source's text (CR 612); the trigger is about that permanent (`StackItem::subject`). Black Panther, Vanguard (Heroes)
/// and Lathliss, Dragon Queen (Dragons) print it.
pub fn another_nontoken_of_subtype_you_control_enters<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source
                && to.is(ZoneKind::Battlefield)
                && !q.obj(*new).token
                && q.controller(*new) == me.controller
                && q.chars(*new).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever another [subtype] you control enters" (CR 603.6a), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): a permanent
/// other than this one, under your control as it entered, that is that creature type (a token too), the type read through
/// the words of the source's text (CR 612); the trigger is about that permanent (`StackItem::subject`). Thalia's Lieutenant (Humans),
/// Youthful Valkyrie (Angels), Mausoleum Wanderer (Spirits), Woodland Weavemaster (Elves), Crossbones, Yellowjacket, Swordsman and
/// Baron Strucker (Villains) print it.
pub fn another_of_subtype_you_control_enters<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source
                && to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.chars(*new).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a creature you control attacks" (CR 508.3a, 603.2c): declaring attackers names each attacker in its own event, so
/// the ability triggers once for each creature of its controller's that attacks, and is about that attacker. A creature put onto
/// the battlefield attacking was never declared (CR 508.4) and triggers nothing. Shared Animosity, Connecting the Dots and
/// Ingris Stingerquill print it.
pub fn creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "Whenever a creature you control with power `N` or less attacks" (CR 508.3a, 603.2): a creature its controller has attacks (the shared
/// matcher, about that attacker) and its power is `N` or less as the attack is declared, one below 0 too. Cavalcade of Calamity (1),
/// Raid Bombardment (2) and MacCready, Lamplight Mayor (2) print it.
pub fn creature_you_control_attacks_with_power_at_most<const N: i32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = creature_you_control_attacks(q, me, event)?;
    let Target::Object(attacker) = fired.subject else { return None };
    (q.chars(attacker).power.unwrap_or(0) <= N).then_some(fired)
}

/// "Whenever a creature you control with a +1/+1 counter on it attacks" (CR 508.3a, 603.2, 122.1): a creature its controller has
/// attacks (the shared matcher, about that attacker) and, as the attack is declared, has a +1/+1 counter on it. It is not an
/// intervening "if", so the counters are read again as the ability resolves. Byrke, Long-Ear of the Law and Elite Scaleguard
/// print it.
pub fn creature_you_control_with_a_plus_one_counter_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = creature_you_control_attacks(q, me, event)?;
    let Target::Object(attacker) = fired.subject else { return None };
    (q.obj(attacker).counters(CounterKind::PlusOne) > 0).then_some(fired)
}

/// "Whenever a creature attacks" (CR 508.3a, 603.2c): any player's, once for each creature declared as an attacker, whatever it
/// attacks, and about that creature (`StackItem::subject`). A creature put onto the battlefield attacking was never declared
/// (CR 508.4) and triggers nothing. Impulsive Maneuvers and Righteous Cause print it.
pub fn a_creature_attacks(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "Whenever a creature attacks you or a planeswalker you control" (CR 508.1, 603.2): each creature, separately, the ability
/// being about it (`Fired::about`). "You" is the ability's controller (for a delayed ability, whoever created it, CR 603.7d);
/// a planeswalker counts when that player controls it as the attack is declared. Tamiyo, Seasoned Scholar and Jace, Reality
/// Sculptor print it.
pub fn creature_attacks_you_or_a_planeswalker_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender, .. } => {
            let you = me.controller;
            let at_you = match defender {
                Target::Player(p) => *p == you,
                Target::Object(id) => q.controller(*id) == you && q.chars(*id).is(CardType::Planeswalker),
                _ => false,
            };
            if at_you { Fired::about(Target::Object(*attacker)) } else { None }
        }
        _ => None,
    }
}

/// "Whenever one or more artifact creatures you control attack" (CR 508.1m, 603.2c): each artifact creature this ability's controller
/// declares as an attacker, the ability being about it, so with `.once_per_batch()` the creatures of one declaration are one batch
/// (`Query::event_objects`). Alibou, Ancient Witness and Aloy, Savior of Meridian print it.
pub fn you_attack_with_an_artifact_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && q.chars(*attacker).is(CardType::Artifact) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Whenever one or more creatures attack you" (CR 508.1, 603.2c): each creature declared as an attacker of this ability's controller,
/// the ability being about it (`Fired::about`), so with `.once_per_batch()` the creatures of one declaration that
/// attack the ability's controller are one batch (`Query::event_objects`). Any creature counts, whoever controls it; one
/// attacking a planeswalker or battle you control does not. Sabotage Strategist and Orim's Prayer print it.
pub fn creature_attacks_you(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if *p == me.controller => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

pub const CREATURE_ATTACKS_YOU: Trigger = when_asked(EventMask::ATTACKS, creature_attacks_you);

/// "Whenever an opponent attacks you with two or more creatures" (CR 508.3e, 603.2): one declaration of attackers (CR 508.1)
/// with two or more of them attacking this ability's controller - the player, so a creature attacking a planeswalker or
/// battle they control is not one of them, and neither is a creature put onto the battlefield attacking (CR 508.3e, 508.4).
/// The creatures declared attacking you are the attacking player's, an opponent's (CR 506.2). Each declaration is its own:
/// an additional combat phase's attack triggers it again (Trouble in Pairs's ruling). Everett K. Ross, Hapless Attaché and
/// Trouble in Pairs print it.
pub fn an_opponent_attacks_you_with_two_or_more_creatures(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { .. } if q.state().attackers.iter().filter(|a| a.target == Target::Player(me.controller)).count() >= 2 => Fired::PLAIN,
        _ => None,
    }
}

pub const AN_OPPONENT_ATTACKS_YOU_WITH_TWO_OR_MORE_CREATURES: Trigger =
    when_asked(EventMask::ATTACKERS_DECLARED, an_opponent_attacks_you_with_two_or_more_creatures);

/// "Whenever an opponent attacks you" (CR 508.1b, 603.2c): one declaration, however many creatures attack, with at least one
/// attacking you, not a planeswalker you control or a battle you protect. The ability is about the attacking player
/// (`Fired::about`). Emberwilde Captain prints it, and Suppressor Skyguard as "whenever a player attacks you".
pub fn an_opponent_attacks_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. } if q.state().attackers.iter().any(|a| a.target == Target::Player(me.controller)) => {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

pub const AN_OPPONENT_ATTACKS_YOU: Trigger = when_asked(EventMask::ATTACKERS_DECLARED, an_opponent_attacks_you);

/// "Whenever a nontoken creature enters" (CR 603.6a, 111.1): any player's creature that is no token. The ability is about the creature
/// (`Fired::about`), for "that creature's controller" and "a copy of that creature". Dual Nature and Genesis Chamber print it; Bramble
/// Sovereign ("another") and Faerie Artisans ("under an opponent's control") narrow it.
pub fn a_nontoken_creature_enters(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Creature) && !q.obj(*new).token =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a creature an opponent controls enters" (CR 603.6a): any creature, token or not, under the control of a player
/// other than this ability's controller as it entered. The ability is about that player (`Fired::about`), for "deals 1 damage
/// to that player". Authority of the Consuls and Gideon the Oathless print it.
pub fn opponents_creature_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) != me.controller && q.chars(*new).is(CardType::Creature) =>
        {
            Fired::about(Target::Player(q.controller(*new)))
        }
        _ => None,
    }
}

/// "Whenever a [kind of] land an opponent controls enters" (CR 603.6a): the land, under the control of a player other than this
/// ability's controller as it entered, played or put there, for the card to judge the quality it names. Shattered Angel (any
/// land) and Spectrum Sentinel (a nonbasic one) print it.
pub fn opponents_land_entering(q: &dyn Query, me: &Asker, event: &Event) -> Option<ObjectId> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) != me.controller && q.chars(*new).is(CardType::Land) =>
        {
            Some(*new)
        }
        _ => None,
    }
}

/// "Whenever an artifact you control enters" (CR 603.6a): any artifact, this one included if it is one, under your control as
/// it entered. Tezzeret, Cruel Captain and Chandra, Spark Hunter's emblem print it; Dowsing Device's "this artifact or another
/// artifact you control enters" names itself whatever it is (CR 700.7), `this_or_another_of_types_you_control_enters`.
pub fn artifact_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.chars(*new).is(CardType::Artifact) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever another artifact you control enters" (CR 603.6a): an artifact other than this permanent, under your control as it
/// entered. Machinesmith Automaton, Mechan Assembler, Oreplate Pangolin and Rook Turret print it; Kappa Cannoneer's "this
/// creature or another artifact you control enters" is `this_or_another_of_types_you_control_enters`.
pub fn another_artifact_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source
                && to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.chars(*new).is(CardType::Artifact) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever an artifact enters" (CR 603.6a): an artifact entering the battlefield under anyone's control, the source included if it
/// is one. Battered Golem, Grinding Station, Leonin Elder and Vermiculos print it.
pub fn an_artifact_enters(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Artifact) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a land is put into a graveyard from the battlefield" (CR 603.2, 603.10a): any land, anyone's, as it last was on the
/// battlefield. The land is the trigger's subject. Dingus Egg and Akki Raider print it.
pub fn land_put_into_a_graveyard_from_the_battlefield(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.chars(*old).is(CardType::Land) =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Whenever an artifact is put into a graveyard from the battlefield" (CR 603.10a): any artifact, anyone's, a token too (it is put
/// into the graveyard before it ceases to exist, CR 704.5d), as it last was on the battlefield. A card that goes to a graveyard from
/// anywhere else, or a permanent that is not an artifact or goes to another zone, does not trigger it. Krenko, Baron of Tin Street and
/// Molder Beast print it.
pub fn artifact_put_into_a_graveyard_from_the_battlefield(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.chars(*old).is(CardType::Artifact) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever a creature enters" (CR 603.6a): a creature under any player's control, a token as much as a card, this permanent
/// itself included if it enters as one. Beck (of Beck // Call), Blasting Station and Intruder Alarm print it.
pub fn creature_enters(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Creature) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// `creature_enters` for an ability whose effect goes on to speak of that creature ("deals 2 damage to it", "shares a creature type
/// with it"): the creature is the trigger's subject (`StackItem::subject`). Aether Flash and Mana Echoes print it.
pub fn creature_enters_about_it(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Creature) => {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a [subtype] creature enters" (CR 603.6a), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): a creature with that subtype
/// as it entered, under any player's control, the type read through the words of the source's text (CR 612.2). The creature is the
/// trigger's subject. Cloak and Dagger prints it for Rogues, Diviner's Wand for Wizards, Thornbite Staff for
/// Shamans and Obsidian Battle-Axe for Warriors.
pub fn creature_of_subtype_enters<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.chars(*new).is(CardType::Creature)
                && q.chars(*new).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a [subtype] enters" (CR 603.6a, 109.2), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): a permanent with that subtype,
/// a creature or not, under any player's control, this permanent itself included, the type read through the words of the source's
/// text (CR 612.2). The permanent is the trigger's subject. Totem Speaker prints it for Beasts and Baru, Fist of Krosa for Forests.
pub fn of_subtype_enters<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.chars(*new).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever a land enters" (CR 603.6a): a land under any player's control, played or put onto the battlefield, once for each.
/// The land is the trigger's subject ("that land's controller"). Ankh of Mishra and Lifegift print it.
pub fn a_land_enters(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Land) => {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever another creature enters" (CR 603.6a): a creature other than this permanent, under any player's control, a
/// token as much as a card, the ones entering together with this permanent included. The entering creature is the
/// trigger's subject. Rampaging Ferocidon and Selvala, Heart of the Wilds print it.
pub fn another_creature_enters(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if *new != source && to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Creature) => {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever another creature you control enters" (CR 603.6a): a creature other than this permanent, under your control
/// as it entered. The entering creature is the trigger's subject. Aunt May and Guide of Souls print it.
pub fn another_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source
                && to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.chars(*new).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever another colorless creature you control enters" (CR 603.6a, 105.2c): `another_creature_you_control_enters`, of a
/// creature with no color as it stands on the battlefield (`Chars.colors` empty, a colored one being no match). The trigger's
/// subject is the entering creature. Flayer Drone and Glaring Fleshraker print it.
pub fn another_colorless_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = another_creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    if q.chars(*new).colors.is_empty() { Some(fired) } else { None }
}

/// "Whenever a creature you control with flying enters" (CR 603.6a, 702.9): a creature under your control as it enters, the source
/// included, that has flying as it enters (the layers give it, CR 603.6a), about that creature. A source that something else gives
/// flying to sees its own entry. Dragon Tempest and Waterkin Shaman print it.
pub fn creature_you_control_with_flying_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    q.chars(*new).has(Keyword::Flying).then_some(fired)
}

/// "Whenever another creature you control with flying enters" (CR 603.6a, 702.9): a creature other than the source, under your control
/// as it enters, that has flying as it enters (the layers give it, CR 603.6a). Momo, Friendly Flier prints it.
pub fn another_creature_you_control_with_flying_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    another_creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    if q.chars(*new).has(Keyword::Flying) { Fired::PLAIN } else { None }
}

/// "Whenever this creature or another creature you control with flying enters" (CR 603.6a, 702.9): the source itself entering, flying
/// or not, or another creature you control that has flying as it enters. The subject is the creature that entered. Archon of Redemption
/// and Plumecreed Mentor print it.
pub fn this_or_another_creature_you_control_with_flying_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_enters(q, me.source, event).or_else(|| another_creature_you_control_with_flying_enters(q, me, event))?;
    let Event::ZoneChange { new, .. } = event else { return None };
    Fired::about(Target::Object(*new))
}

/// Card-type sets for the `TYPES` parameter of the "[types] dies" and "[types] enters" matchers: `TypeSet(..).0`, an object
/// qualifying if it has any one of them. Card types are no words a text-changing effect can change (CR 612.2), so the set is
/// fixed.
pub mod types {
    use cantrip_api::{CardType, TypeSet};

    pub const CREATURE: u16 = TypeSet::of(&[CardType::Creature]).0;
    pub const CREATURE_OR_ARTIFACT: u16 = TypeSet::of(&[CardType::Creature, CardType::Artifact]).0;
    pub const CREATURE_OR_PLANESWALKER: u16 = TypeSet::of(&[CardType::Creature, CardType::Planeswalker]).0;
    pub const ARTIFACT: u16 = TypeSet::of(&[CardType::Artifact]).0;
    pub const ENCHANTMENT: u16 = TypeSet::of(&[CardType::Enchantment]).0;
    pub const INSTANT: u16 = TypeSet::of(&[CardType::Instant]).0;
    pub const LAND: u16 = TypeSet::of(&[CardType::Land]).0;
    pub const PLANESWALKER: u16 = TypeSet::of(&[CardType::Planeswalker]).0;
}

/// Which objects of a kind a trigger condition names: "a [kind]", "another [kind]" or "this [permanent] or another [kind]".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    /// "A [kind]": any object of the kind, this one included while it is one.
    A,
    /// "Another [kind]": any object of the kind but this one.
    Another,
    /// "This [permanent] or another [kind]" ("[Name] or another [kind]"): this object whatever it is at the time (CR 700.7: "this
    /// creature" and the card's name refer to that object even if it isn't a creature then), or another object of the kind.
    ThisOrAnother,
}

impl Which {
    /// Whether `object` is one this condition names, for the ability whose source is `source`; `of_kind` says whether it is of
    /// the kind, as it is or as it last was. This is the self clause of "this or another" (CR 700.7): a matcher for such a text
    /// asks it rather than writing `object == source ||` again.
    pub fn admits(self, source: ObjectId, object: ObjectId, of_kind: impl FnOnce() -> bool) -> bool {
        match self {
            Which::A => of_kind(),
            Which::Another => object != source && of_kind(),
            Which::ThisOrAnother => object == source || of_kind(),
        }
    }
}

/// The permanent a dies event is about (CR 700.4: put into a graveyard from the battlefield), as it last existed there, when it
/// is one `which` names among those `of_kind` admits (CR 603.10a: a leaves-the-battlefield ability looks back). Every death is
/// its own event, so several dying at once trigger once each, this permanent among them.
pub fn dying(q: &dyn Query, source: ObjectId, which: Which, event: &Event, of_kind: impl FnOnce(&dyn Query, ObjectId) -> bool) -> Option<ObjectId> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && which.admits(source, *old, || of_kind(q, *old)) =>
        {
            Some(*old)
        }
        _ => None,
    }
}

/// "Whenever this creature or another creature you control with power N or greater dies" (CR 700.4, 603.10a, 700.7): this creature
/// whatever its power, as it last was (`Which::ThisOrAnother` admits the source without asking); another creature only when it
/// was a creature with power N or more as it last was on the battlefield, and its controller then was the source's controller.
/// Warbeast of Gorgoroth (N = 4) and Mycoid Shepherd (N = 5) print it.
pub fn this_or_creature_you_control_with_power_at_least<const N: i32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::ThisOrAnother, event, |q, id| {
        q.chars(id).is(CardType::Creature) && q.chars(id).power.is_some_and(|power| power >= N)
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// `dying` for "put into your graveyard from the battlefield" (CR 603.10a, 400.3): the permanent as it last was on the battlefield, when
/// it went to the graveyard of the ability's controller. A permanent goes to its owner's graveyard, so one the controller only had
/// control of is not put into theirs, and one of theirs an opponent controlled is. Enduring Renewal, Guan Yu, Sainted Warrior and
/// Nether Traitor print it.
pub fn dying_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event, of_kind: impl FnOnce(&dyn Query, ObjectId) -> bool) -> Option<ObjectId> {
    match event {
        Event::ZoneChange { to, .. } if *to == Zone::graveyard(me.controller) => dying(q, me.source, Which::A, event, of_kind),
        _ => None,
    }
}

/// "Whenever a [permanent] an opponent controls [dies / is put into a graveyard]" (CR 700.4, 603.10a) for an ability that speaks of
/// both that card and that opponent: the ability is about the permanent, whose card "that card" finds (CR 400.7e), and `data[0]` is
/// the player who last controlled it, in whoever's graveyard it is (CR 608.2h). Prince of Thralls (any permanent) and Meathook
/// Massacre II (a creature) print it.
pub fn dying_under_an_opponent(q: &dyn Query, me: &Asker, event: &Event, of_kind: impl FnOnce(&dyn Query, ObjectId) -> bool) -> Option<Fired> {
    let old = dying(q, me.source, Which::A, event, |q, id| q.controller(id) != me.controller && of_kind(q, id))?;
    Some(Fired { subject: Target::Object(old), data: [u32::from(q.controller(old).0), 0] })
}

/// Whether `id` has one of the card types in `TYPES` (`types`), as it is or as it last existed.
fn has_types<const TYPES: u16>(q: &dyn Query, id: ObjectId) -> bool {
    q.chars(id).types.0 & TYPES != 0
}

/// "Whenever a [types] dies" (CR 700.4, 603.10a), `TYPES` a set from `types`, looked back on: any permanent of those types,
/// anyone's, as it last was on the battlefield. The ability carries the player who then controlled it (CR 608.2h). On a
/// permanent or an emblem alike (the Sephiroth, One-Winged Angel emblem), a dies ability is a leaves-the-battlefield ability
/// wherever it functions from, and looks back (`CardTable::looks_back`). `creature_dies` is the creature's.
pub fn of_types_dies<const TYPES: u16>(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let old = dying(q, source, Which::A, event, has_types::<TYPES>)?;
    Fired::about(Target::Player(q.controller(old)))
}

/// "Whenever another [types] dies" (CR 700.4, 603.10a): `of_types_dies` for a permanent other than the source.
pub fn another_of_types_dies<const TYPES: u16>(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let old = dying(q, source, Which::Another, event, has_types::<TYPES>)?;
    Fired::about(Target::Player(q.controller(old)))
}

/// "Whenever this [creature] or another [types] dies" (CR 700.4, 603.10a, 700.7): `of_types_dies`, and this permanent whatever
/// it is as it dies. Blood Artist prints it (creatures, `THIS_OR_ANOTHER_CREATURE_DIES`).
pub fn this_or_another_of_types_dies<const TYPES: u16>(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let old = dying(q, source, Which::ThisOrAnother, event, has_types::<TYPES>)?;
    Fired::about(Target::Player(q.controller(old)))
}

/// "Whenever a [types] you control dies" (CR 700.4, 603.10a), `TYPES` a set from `types`, looked back on: a permanent of those
/// types as it last was on the battlefield, under the controller it last had, on a permanent or an emblem alike; one of two of
/// the types (an artifact creature) is one event and triggers once.
pub fn of_types_you_control_dies<const TYPES: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::A, event, has_types::<TYPES>)?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Whenever another [types] you control dies" (CR 700.4, 603.10a): `of_types_you_control_dies` for a permanent other than the
/// source. Edgar, Ancient Bloodlord and Massacre Girl, Most Wanted (creatures or planeswalkers), G'raha Tia, Judge Magister
/// Gabranth and Marionette Apprentice (creatures or artifacts) print it.
pub fn another_of_types_you_control_dies<const TYPES: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::Another, event, has_types::<TYPES>)?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Whenever this [creature] or another [types] you control dies" (CR 700.4, 603.10a, 700.7): `of_types_you_control_dies`, and
/// this permanent whatever it is as it dies (a creature turned into a noncreature Vehicle by Swift Reconfiguration still
/// triggers it). Zulaport Cutthroat (creatures), Cruel Celebrant (creatures or planeswalkers), Al Bhed Salvagers and Susurian
/// Voidborn (creatures or artifacts) print it.
pub fn this_or_another_of_types_you_control_dies<const TYPES: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::ThisOrAnother, event, has_types::<TYPES>)?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Whenever a creature dies" (CR 700.4, 603.10a): `of_types_dies` for creatures. Fecundity and Ashes of the Abhorrent print it.
pub fn creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    of_types_dies::<{ types::CREATURE }>(q, source, event)
}

/// "Whenever a creature an opponent controls dies" (CR 700.4, 603.10a): a creature as it last was on the battlefield, under the
/// controller it last had, who is an opponent of this permanent's controller; the ability is about that player. Shriek,
/// Treblemaker and The Meathook Massacre print it.
pub fn creature_an_opponent_controls_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.controller(*old) == me.controller => None,
        _ => creature_dies(q, me.source, event),
    }
}

/// "Whenever a nontoken creature an opponent controls dies" (CR 700.4, 603.10a, 111.7): a creature an opponent controlled as it
/// died that was not a token, looked back on as it last was on the battlefield. The ability is about that creature, from which
/// "that card" and "it" find what it became (CR 400.7e). Vraska, the Silencer and Shelob, Dread Weaver print it.
pub fn nontoken_creature_an_opponent_controls_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    if q.obj(*old).token {
        return None;
    }
    creature_an_opponent_controls_dies(q, me, event)?;
    Fired::about(Target::Object(*old))
}

/// "Whenever another creature dies" (CR 700.4, 603.10a): a creature other than the source, using its last-known
/// characteristics. Battle-Scarred Survivalist and Sephiroth, Fabled SOLDIER print it.
pub fn another_creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    another_of_types_dies::<{ types::CREATURE }>(q, source, event)
}

/// "Whenever another nontoken creature dies" (CR 700.4, 603.10a, 111.7): `another_creature_dies` for a creature that was not a
/// token, looked back on as it last was on the battlefield. The ability is about the creature that died, from which "it" finds
/// the card it became (CR 400.7). High Society Hunter and Koh, the Face Stealer print it.
pub fn another_nontoken_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if !q.obj(*old).token => another_creature_dies(q, me.source, event).and(Fired::about(Target::Object(*old))),
        _ => None,
    }
}

/// "Whenever a nontoken creature dies" (CR 700.4, 603.10a, 111.7): any creature, its controller no matter, that was not a token,
/// looked back on as it last was on the battlefield; the ability is about that creature, so "it" finds the card it became
/// (CR 400.7). Mimic Vat and Life Insurance print it.
pub fn a_nontoken_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if !q.obj(*old).token => creature_dies(q, me.source, event).and(Fired::about(Target::Object(*old))),
        _ => None,
    }
}

/// "Whenever an attacking creature you control dies" (CR 506.4, 603.10a, 700.4): `creature_you_control_dies` of one that was
/// attacking as it last was on the battlefield. The trigger is about that creature, whose card in the graveyard "that card" finds
/// (CR 400.7e). Ares, God of War and Brazen Cannonade print it.
pub fn attacking_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if q.was_attacking(*old) => Fired::about(Target::Object(*old)),
        _ => None,
    }
}

/// "Whenever a creature you control dies" (CR 700.4, 603.10a): `of_types_you_control_dies` for creatures, this one included only
/// while it is a creature. Grave Venerations and Warhost's Frenzy print it.
pub fn creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    of_types_you_control_dies::<{ types::CREATURE }>(q, me, event)
}

/// "Whenever a face-down creature you control dies" (CR 700.4, 603.10a): the creature as it last was on the battlefield, face
/// down there. The trigger is about it, so its card in the graveyard is found as it resolves. Yarus, Roar of the Old Gods and
/// Cryptic Pursuit print it.
pub fn face_down_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).face_down => {
            creature_you_control_dies(q, me, event)?;
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Whenever this creature or another creature you control dies" (CR 700.4, 603.10a, 700.7): `this_or_another_of_types_you_control_dies`
/// for creatures. Zulaport Cutthroat and Vengeful Bloodwitch print it.
pub fn this_or_another_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_or_another_of_types_you_control_dies::<{ types::CREATURE }>(q, me, event)
}

/// "Whenever this creature or another creature you control dies, if it had counters on it" (CR 700.4, 700.7, 603.4, 603.10a):
/// `this_or_another_creature_you_control_dies`, narrowed to a permanent that had counters of any kind as it last was on the
/// battlefield. Each is its own event, so several dying together trigger once each. The trigger is about that permanent
/// (`Fired::about`), which `effects::put_the_subjects_counters_on_target` reads. Host of the Hereafter and Reluctant Role
/// Model print it.
pub fn this_or_another_creature_you_control_with_counters_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_or_another_creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).has_counters() => Fired::about(Target::Object(*old)),
        _ => None,
    }
}

/// "Whenever a creature you control with a [kind] counter on it dies" (CR 700.4, 603.10a, 122.1), `KIND` a `CounterKind` as `usize`:
/// `creature_you_control_dies`, narrowed to a creature that had a counter of that kind on it as it last was on the battlefield. Each
/// creature is its own event, so creatures dying together trigger once each, and this permanent too, if it died with one. The
/// trigger is about the creature as it last existed (`Fired::about`; `event_subject`, `item.subject`), whose cards in the graveyard
/// (every card of a merged permanent, CR 731.3c) "exile it" and "other" read through `found_all_after_move`.
/// Illicit Masquerade (impostor) prints it.
pub fn creature_you_control_with_counter_dies<const KIND: usize>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).counters(CounterKind::ALL[KIND]) > 0 => {
            creature_you_control_dies(q, me, event)?;
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Whenever a creature you control with a +1/+1 counter on it dies" (CR 700.4, 603.10a): `creature_you_control_with_counter_dies`
/// for +1/+1 counters. Meltstrider Eulogist and Explorer's Cache print it.
pub fn creature_you_control_with_a_plus_one_counter_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    creature_you_control_with_counter_dies::<{ CounterKind::PlusOne as usize }>(q, me, event)
}

/// "Whenever a creature with a [kind] counter on it dies" (CR 700.4, 603.10a, 122.1), `KIND` a `CounterKind` as `usize`: any
/// creature, whoever controlled it, that had a counter of the kind on it as it last was on the battlefield, this permanent
/// among them. Each is its own event, so creatures dying together trigger once each. The Scorpion God and Dread Tiller print it
/// with -1/-1 counters.
pub fn creature_with_counter_dies<const KIND: usize>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).counters(CounterKind::ALL[KIND]) > 0 => creature_dies(q, me.source, event).and(Fired::PLAIN),
        _ => None,
    }
}

/// "Whenever a creature an opponent controls with a [kind] counter on it dies" ("a creature you don't control with ...", CR
/// 700.4, 603.10a, 122.1), `KIND` a `CounterKind` as `usize`: a creature an opponent controlled as it died, with a counter of the
/// kind as it last was on the battlefield. The ability is about that creature, from which "that card" finds what it became
/// (CR 400.7e). Necroskitter and The Reaper, King No More (-1/-1) and Toxrill, the Corrosive (slime) print it.
pub fn creature_an_opponent_controls_with_counter_dies<const KIND: usize>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).counters(CounterKind::ALL[KIND]) > 0 => {
            creature_an_opponent_controls_dies(q, me, event)?;
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Whenever this creature or another nontoken [subtype] you control dies" (CR 700.4, 603.10a, 700.7, 111.7), `SUBTYPE` a
/// `Subtype` as `u16` (`lands::sub`), read through the words of the source's text (CR 612): "nontoken" and the subtype qualify
/// only "another ...", so this permanent triggers it whatever it is, a token copy included; another permanent of the subtype
/// only if it was not a token, under the controller it last had. Polukranos, Engine of Ruin (Hydras), Headless Rider
/// (Zombies) and Scion of Opulence (Vampires) print it.
pub fn this_or_another_nontoken_of_subtype_you_control_dies<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::ThisOrAnother, event, |q, old| {
        !q.obj(old).token && q.chars(old).has_subtype(crate::lands::word(q, me.source, SUBTYPE))
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Whenever a [subtype] you control dies" (CR 700.4, 603.10a), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`), looked back on: a
/// permanent that had that subtype as it last was on the battlefield (a creature or not, CR 109.2, 205.3), under the controller it
/// last had, the type read through the words of the source's text (CR 612). This permanent too, if it is one. Bishop of Wings
/// (Angels) and Slimefoot, the Stowaway (Saprolings) print it.
pub fn of_subtype_you_control_dies<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    of_subtype_you_control_dying::<SUBTYPE>(q, me, Which::A, event)
}

/// "Whenever another [subtype] you control dies" (CR 700.4, 603.10a): `of_subtype_you_control_dies` for a permanent other than this
/// one. Boggart Cursecrafter (Goblins) and Aatchik, Emerald Radian (Insects) print it.
pub fn another_of_subtype_you_control_dies<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    of_subtype_you_control_dying::<SUBTYPE>(q, me, Which::Another, event)
}

/// "Whenever this creature or another [subtype] you control dies" (CR 700.4, 603.10a, 700.7): `of_subtype_you_control_dies`, and
/// this permanent whatever its types as it dies ("this creature", not "this Vampire": one that lost its creature types and kept
/// its abilities still triggers). Kalastria Highborn (Vampires) and Omnath, Locus of Rage (Elementals) print it.
pub fn this_or_another_of_subtype_you_control_dies<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    of_subtype_you_control_dying::<SUBTYPE>(q, me, Which::ThisOrAnother, event)
}

fn of_subtype_you_control_dying<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, which: Which, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, which, event, |q, old| q.chars(old).has_subtype(crate::lands::word(q, me.source, SUBTYPE)))?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Whenever you attack with one or more [subtype]s" (CR 508.1m, 603.2c): a creature its controller declares as an attacker that
/// has the subtype, `SUBTYPE` a `Subtype` as `u16` (`lands::sub`), read through the words of the source's text (CR 612). The
/// attackers declared together are one batch, so with `once_per_batch` the ability triggers once however many attack; each is
/// the subject. Hired Claw (Lizards) and Choco, Seeker of Paradise (Birds) print it. Without `once_per_batch` it is "whenever a
/// [subtype] you control attacks", once for each such attacker: Zoraline, Cosmos Caller (Bats), Tolsimir, Midnight's Light
/// (Wolves), Leeching Sliver, Harald Unites the Elves and Origin of the Hidden Ones (Assassins, this turn) print that.
pub fn you_attack_with_a_creature_of_subtype<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. }
            if q.controller(*attacker) == me.controller && q.chars(*attacker).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Whenever your commander deals combat damage to a player" (CR 510.2, 903.3): a commander you own, whoever controls it, judged as it
/// was when it dealt the damage. Archivist of Gondor and Jocasta, Automaton Avenger print it.
pub fn your_commander_deals_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.obj(*source).commander && q.obj(*source).owner == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you attack with your commander" (CR 508.1m, 903.3): an attacker you control and declared that is a commander you own.
/// With `once_per_batch` it triggers once though two commanders (CR 702.124) attack together; each is the subject. W'Kabi, Shield of
/// the Nation and Jocasta, Automaton Avenger print it.
pub fn you_attack_with_your_commander(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. }
            if q.controller(*attacker) == me.controller && q.obj(*attacker).commander && q.obj(*attacker).owner == me.controller =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Whenever an opponent loses life" (CR 119.3, 603.2): one event for each time life is lost, damage and paying life included,
/// and none when none is (a loss of 0, or damage that was prevented). "An opponent" is read against the ability's controller
/// (CR 603.7d-e), and a player who has left the game is no one's opponent (CR 800.4a). The player is the subject and the
/// trigger carries how much was lost. Bloodthirsty Conqueror and Kefka, Ruler of Ruin (on its controller's turn) print it.
pub fn opponent_loses_life(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta, .. } if *delta < 0 && q.state().opponents(me.controller).any(|p| p == *player) => {
            Some(Fired { subject: Target::Player(*player), data: [delta.unsigned_abs(), 0] })
        }
        _ => None,
    }
}

/// "Whenever another creature you control dies" (CR 700.4, 603.10a): a creature other than the source, looked back on as it last
/// was on the battlefield, under the controller it last had. Heirloom Auntie and Pitiless Plunderer print it.
pub fn another_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    another_of_types_you_control_dies::<{ types::CREATURE }>(q, me, event)
}

/// A creature `which` names leaving the battlefield without dying (CR 603.6c, 603.10a, 700.4): as it last was on the battlefield,
/// under the controller it last had, going to any zone but the graveyard (hand, library, exile, command zone; a token that goes to
/// the graveyard dies). This permanent looks back on its own departure.
fn creature_you_control_leaving_without_dying(q: &dyn Query, me: &Asker, which: Which, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && !to.is(ZoneKind::Graveyard)
                && which.admits(me.source, *old, || q.chars(*old).is(CardType::Creature))
                && q.obj(*old).controller == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever this creature or another creature you control leaves the battlefield without dying" (CR 603.6c, 603.10a, 700.4,
/// 700.7): a creature you control, or this permanent whatever it is as it leaves. Three Tree Scribe prints it.
pub fn this_or_another_creature_you_control_leaves_without_dying(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    creature_you_control_leaving_without_dying(q, me, Which::ThisOrAnother, event)
}

/// "Whenever [a] creature you control leaves the battlefield without dying" (CR 603.6c, 603.10a, 700.4): any creature you
/// control, this permanent too while it is one. With `.once_per_batch()` it is "one or more creatures you control". Aang,
/// Airbending Master prints it.
pub fn creature_you_control_leaves_without_dying(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    creature_you_control_leaving_without_dying(q, me, Which::A, event)
}

/// "Whenever a creature you control leaves the battlefield" (CR 603.6c, 603.10a), looked back on: the creature as it last was on
/// the battlefield, under the controller it last had, to whichever zone it went, the source too while it is a creature.
/// Ninja Teen and Outpost Siege print it.
pub fn creature_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. } if from.is(ZoneKind::Battlefield) && q.chars(*old).is(CardType::Creature) && q.obj(*old).controller == me.controller => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever [this] or another nontoken creature you control leaves the battlefield" (CR 603.6c, 603.10a, 700.4, 700.7): a creature
/// you control leaving the battlefield to any zone, dying included, looked back on as it last was. This permanent whatever it is;
/// another creature only if it is not a token ("nontoken", CR 111.1). Rat King, Pale Piper and Splinter, the Mentor print it.
pub fn this_or_another_nontoken_creature_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield)
                && Which::ThisOrAnother.admits(me.source, *old, || !q.obj(*old).token && q.chars(*old).is(CardType::Creature))
                && q.controller(*old) == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever another creature you control leaves the battlefield" (CR 603.6c, 603.10a), looked back on: a creature other than
/// the source, under its controller's control as it last was on the battlefield, to whichever zone it went. Dying counts too
/// (unlike `another_creature_you_control_leaves_without_dying`). Aang at the Crossroads and Lunarch Veteran print it.
pub fn another_creature_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if *old != me.source
                && from.is(ZoneKind::Battlefield)
                && q.chars(*old).is(CardType::Creature)
                && q.obj(*old).controller == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever a permanent you control leaves the battlefield, if it had counters on it" (CR 603.6c, 603.10a, 603.4): looked back
/// on, so the permanent is judged as it last was on the battlefield - under the controller it last had, with counters of any
/// kind, wherever it went. Each permanent is its own event, so permanents leaving together trigger once each, and the source
/// leaving with them still sees them. The trigger is about that permanent. Resourceful Defense prints it.
pub fn permanent_you_control_with_counters_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield) && q.obj(*old).controller == me.controller && q.obj(*old).has_counters() =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Whenever another permanent you control leaves the battlefield, if it had counters on it" (CR 603.6c, 603.10a, 603.4):
/// `permanent_you_control_with_counters_leaves` of a permanent other than the source. Angelic Sleuth prints it.
pub fn another_permanent_you_control_with_counters_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    permanent_you_control_with_counters_leaves(q, me, event).filter(|fired| fired.subject != Target::Object(me.source))
}

/// "Whenever one or more other creatures you control leave the battlefield without dying" (CR 603.6c, 603.10a): the creatures
/// other than the source; add `.once_per_batch()` for "one or more". Dour Port Mage prints it.
pub fn another_creature_you_control_leaves_without_dying(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    creature_you_control_leaving_without_dying(q, me, Which::Another, event)
}

/// "Whenever you cast a spell during your turn" (CR 603.2, 601.2i): a spell cast (not copied, CR 707.10) by this permanent's
/// controller while they are the active player. Whose turn it is belongs to the event, so nothing asks it again as the ability
/// resolves. Chakram Retriever prints it, and Geralf, the Fleshwright of a spell other than the first.
pub fn spell_you_cast_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if *player == me.controller && q.state().turn.active == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you cast a spell during an opponent's turn" (CR 603.2, 601.2i): a spell cast (not copied, CR 707.10) by this
/// permanent's controller while the active player is another player. Unwelcome Sprite and Voracious Tome-Skimmer print it.
pub fn spell_you_cast_during_an_opponents_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if *player == me.controller && q.state().turn.active != me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// The trigger event of `spell_you_cast_during_an_opponents_turn`.
pub const SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN: Trigger = when_asked(EventMask::SPELL_CAST, spell_you_cast_during_an_opponents_turn);

/// "Whenever you cast your first spell during each opponent's turn" (CR 603.2, 601.2i): `spell_you_cast_during_an_opponents_turn`
/// for the very first spell its controller casts that turn (`Event::SpellCast::nth`, counted from the turn's start). A spell
/// cast before the permanent arrived counts, so the ability does not trigger on the first spell after it arrives (ruling of
/// 2020-01-24); each opponent's turn is its own count. The ability is about the player whose turn
/// it is ("that player's library"). Alela, Cunning Conqueror, Wavebreak Hippocamp and Blightwing Bandit print it.
pub fn first_spell_you_cast_during_an_opponents_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { nth: 1, .. } => spell_you_cast_during_an_opponents_turn(q, me, event)
            .and_then(|_| Fired::about(Target::Player(q.state().turn.active))),
        _ => None,
    }
}

/// The trigger event of `first_spell_you_cast_during_an_opponents_turn`.
pub const FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN: Trigger =
    when_asked(EventMask::SPELL_CAST, first_spell_you_cast_during_an_opponents_turn);

/// "Whenever you cast a creature spell" (CR 603.2): its controller's spells only, judged on the spell as it is on the stack
/// (CR 601.2i), so a card that is a creature only there counts. The spell rides along as the trigger's subject ("that spell":
/// Dancing from Dark to Dawn's mana value). Bontu's Monument, Glimpse of Nature, Silk, Web Weaver and Spider-Man India print it.
pub fn creature_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).is(CardType::Creature) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Whenever you cast a multicolored spell" (CR 603.2): a spell its controller casts that is two or more colors as it is on the
/// stack (CR 105.2b, 601.2i). General Ferrous Rokiric and Mage Tower Referee print it.
pub fn multicolored_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).colors.0.count_ones() >= 2 => Fired::PLAIN,
        _ => None,
    }
}
pub const MULTICOLORED_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, multicolored_spell_you_cast);

/// "Whenever you cast a multicolored spell, ... that spell" (CR 603.2): `multicolored_spell_you_cast` as a trigger that is about the
/// spell cast. Jenson Carthalion, Druid Exile and Mana Cannons print it.
pub const MULTICOLORED_SPELL_YOU_CAST_ABOUT_IT: Trigger = when_asked(EventMask::SPELL_CAST, |q, me, event| match event {
    Event::SpellCast { spell, .. } => multicolored_spell_you_cast(q, me, event).and_then(|_| Fired::about(Target::Object(*spell))),
    _ => None,
});

/// "When you spend this mana to cast a Dragon creature spell" (CR 603.7a, 106.3): a delayed ability a mana ability creates, riding the
/// mana it produced (`Adds::when_spent`), so it triggers once for each mana of it spent - wherever its source has gone by then - and the
/// core counts which mana was. The spell is a creature as it is on the stack (a kindred instant that is a Dragon is none), and "Dragon"
/// is read through the source's text (CR 612.1: Artificial Evolution changes the word). Scaled Nurturer and Lapis Orb of Dragonkind
/// print it.
pub const SPENT_ON_A_DRAGON_CREATURE_SPELL: Trigger = when_asked(EventMask::SPELL_CAST, |q, me, event| match *event {
    Event::SpellCast { spell, .. }
        if q.chars(spell).is(CardType::Creature) && q.chars(spell).has_subtype(q.words(me.source).subtype(Subtype::Dragon)) =>
    {
        Fired::PLAIN
    }
    _ => None,
});

/// "Whenever you cast a spell that's both [color] and [color]" (CR 603.2, 105.2b, 601.2i): a spell its controller casts that has
/// both colors, judged on the spell as it stands on the stack once cast. A hybrid spell counts as each of its colors (CR 105.2),
/// and a spell with a third color still triggers. The two colors are words of this permanent's own text (CR 612.2). Battlegate
/// Mimic (red and white), Nightsky Mimic (white and black), Shorecrasher Mimic (green and blue) and Woodlurker Mimic (black and
/// green) print it.
pub fn you_cast_a_spell_of_both_colors<const A: u8, const B: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => {
            let words = q.words(me.source);
            let colors = q.chars(*spell).colors;
            if colors.has(words.color(Color::ALL[A as usize])) && colors.has(words.color(Color::ALL[B as usize])) {
                Fired::PLAIN
            } else {
                None
            }
        }
        _ => None,
    }
}

/// "Whenever you cast a [subtype] spell" (CR 603.2), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): its controller's spells
/// only, judged on the spell as it is on the stack (CR 601.2i), the type read through the words of the source's text
/// (CR 612). Gev, Scaled Scorch (Lizards) and Madame Hydra (Villains) print it.
pub fn subtype_spell_you_cast<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you cast a Spirit or Arcane spell" (CR 603.2, 601.2i, 205.3): a spell its controller casts, never a copy (CR 707.10),
/// with the creature type Spirit or the spell type Arcane as it is on the stack, both words read through the source's text
/// (CR 612.2). A spell that is both triggers it once. The Bakus (Waxmane, Skullmane and the rest) and Baku Altar print it.
pub fn spirit_or_arcane_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let printed = |word| crate::lands::word(q, me.source, crate::lands::sub(word));
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && [Subtype::Spirit, Subtype::Arcane].into_iter().any(|word| q.chars(*spell).has_subtype(printed(word))) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// `spirit_or_arcane_spell_you_cast` about that spell, for "that spell's mana value" (CR 603.2, 202.3): the Kirins of Saviors of
/// Kamigawa print it (Cloudhoof, Skyfire).
pub fn spirit_or_arcane_spell_you_cast_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    spirit_or_arcane_spell_you_cast(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    Fired::about(Target::Object(*spell))
}

/// "Whenever you cast a noncreature or [subtype] spell" (CR 603.2, 601.2i), `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): one
/// cast event triggers once, whether the spell is noncreature, of the subtype or both, judged on the spell as it is on the
/// stack, the subtype read through the words of the source's text (CR 612). Firespitter Whelp (Dragons), Harnesser of Storms
/// (Otters) and Vision, Spectral Synthezoid print it.
pub fn noncreature_or_subtype_spell_you_cast<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller
                && (!q.chars(*spell).is(CardType::Creature) || q.chars(*spell).has_subtype(crate::lands::word(q, me.source, SUBTYPE))) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you cast a legendary spell" (CR 603.2, 205.4a), about the spell. Rona, Herald of Invasion and Venat, Heart of
/// Hydaelyn print it.
pub fn legendary_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).supertypes.legendary => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Whenever you cast an artifact spell" (CR 603.2). Pinnacle Emissary and Ravenous Robots print it.
pub fn artifact_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).is(CardType::Artifact) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// `deals_combat_damage_to_player` for an ability about the damaged player or the damage: the player is the trigger's
/// subject, with the amount in bounded `data[0]`; `.damage_amount()` freezes the bounded amount. Etali, Primal Conqueror and Fallen Shinobi print it.
pub fn deals_combat_damage_to_player_subject(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. } if kind.is_combat() && *from == source && *amount > 0 => {
            Some(Fired { subject: Target::Player(*p), data: [*amount, 0] })
        }
        _ => None,
    }
}

/// Compatibility name for `deals_combat_damage_to_player_subject`; `.damage_amount()` carries the bounded matched damage quantity.
pub fn deals_combat_damage_to_player_event(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    deals_combat_damage_to_player_subject(q, source, event)
}

/// "Whenever this creature deals combat damage to a player" (CR 510.2, 603.2): its own damage, greater than zero.
/// Bejeweled Warg prints it; Carnage, Crimson Chaos's granted ability has the same condition.
pub fn deals_combat_damage_to_player(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(_), amount, kind, .. } if kind.is_combat() && *from == source && *amount > 0 => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever this creature deals combat damage to an opponent" (CR 510.2, 603.2): its own combat damage to a player who is
/// not its controller, greater than zero (CR 120.8). That player is the trigger's subject and the amount is carried in bounded
/// `data[0]`, so `.damage_amount()` reads "that much". Questing Beast and U.S.S. Prometheus, Prototype's Multivector Assault
/// Mode print it.
pub fn deals_combat_damage_to_an_opponent(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *from == source && *amount > 0 && *p != q.controller(source) =>
        {
            Some(Fired { subject: Target::Player(*p), data: [*amount, 0] })
        }
        _ => None,
    }
}

/// "Whenever enchanted creature deals combat damage to an opponent" (CR 510.2, 603.2), of an Aura: the creature it enchants, more
/// than no damage (CR 120.8), to a player who is an opponent of the Aura's controller - not of the creature's (CR 109.5). The player
/// is the subject and the creature rides in `data[1]`, so that "it" is that creature however the Aura or it has changed by then.
/// Sleeper's Robe and Super State print it.
pub fn attached_creature_deals_combat_damage_to_an_opponent(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, target: Target::Player(player), amount, kind, .. } = event else { return None };
    if kind.is_combat() && *amount > 0 && q.attached_to(asker.source) == Some(*source) && q.state().opponents(asker.controller).any(|p| p == *player) {
        return Some(Fired { subject: Target::Player(*player), data: [0, source.0] });
    }
    None
}

/// "Whenever a creature deals combat damage to one of your opponents" (CR 510.2, 603.2): one trigger for each creature, whichever
/// player controls it, that deals combat damage above zero to a player who is an opponent of `me`'s controller (CR 120.8). The
/// creature is the subject ("its controller", read as the trigger's subject), and the damaged player rides along in `data[0]`
/// ("one of your opponents", read as "that opponent"). Gix, Yawgmoth Praetor and Edric, Spymaster of Trest print it.
pub fn any_creature_deals_combat_damage_to_an_opponent_of_yours(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.chars(*from).is(CardType::Creature) && q.state().opponents(me.controller).any(|o| o == *p) =>
        {
            Some(Fired { subject: Target::Object(*from), data: [u32::from(p.0), 0] })
        }
        _ => None,
    }
}

/// "Whenever this creature deals combat damage" (CR 510.2, 603.2c): damage dealt by `source` (damage of 0 is never dealt, CR 120.8)
/// as combat damage, to anything. Made a trigger by `THIS_DEALS_COMBAT_DAMAGE`, which makes all of it one trigger event: a creature that
/// damages several creatures at once triggers it once, and a double striker once in each combat damage step. Dropkick Bomber's
/// granted ability and Quintessential Katana's print it.
pub fn this_deals_combat_damage(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, kind, amount, .. } if kind.is_combat() && *dealer == source && *amount > 0 => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this creature deals combat damage to a creature" (CR 510.2, 603.2): once for each creature it damages, judged
/// as the damage is dealt, with "that creature" the trigger's subject. Stinkweed Imp prints it, and Kaldra Compleat grants it.
pub fn deals_combat_damage_to_a_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Object(id), amount, kind, .. }
            if kind.is_combat() && *from == source && *amount > 0 && q.chars(*id).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*id))
        }
        _ => None,
    }
}

/// "Whenever a creature you control deals combat damage to a player" (CR 510.2, 603.2): one trigger for each creature and
/// player, with "that player" fixed as the trigger's subject. Vraska, Golgari Queen's emblem and Enduring Curiosity print it.
pub fn creature_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.controller(*from) == me.controller && q.chars(*from).is(CardType::Creature) =>
        {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

/// `creature_you_control_deals_combat_damage_to_player` for an ability that refers to the creature ("put a +1/+1 counter on that
/// creature"): the trigger is about the creature that dealt the damage, one trigger for each creature and player (CR 510.2,
/// 603.2). Sphere Grid and Cazur, Ruthless Stalker print it.
pub fn creature_you_control_deals_combat_damage_to_player_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    creature_you_control_deals_combat_damage_to_player(q, me, event)?;
    let Event::Damage { source: from, .. } = event else { return None };
    Fired::about(Target::Object(*from))
}

/// "Whenever one or more creatures you control deal combat damage to a player" for an ability that refers to them ("one of
/// them") (CR 510.2, 603.2c): `creature_you_control_deals_combat_damage_to_player_about_it`, each dealer a member of the batch of
/// the player it damaged (the player in `data[1]`), so with `once_per_batch().batch_by_data()` it triggers once for each player
/// and the dealers are its `event_objects`. Kaito, Dancing Shadow and Descendants' Fury print it.
pub fn creatures_you_control_deal_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { target: Target::Player(player), .. } = event else { return None };
    let about_it = creature_you_control_deals_combat_damage_to_player_about_it(q, me, event)?;
    Some(Fired { data: [0, player.0 as u32], ..about_it })
}

/// `creature_you_control_deals_combat_damage_to_player` for an ability that refers to the damage ("that many", "that
/// much"): the player is the trigger's subject and the amount of that creature's damage its `data[0]`. Starwinder and Old Gnawbone
/// ("create that many Treasure tokens") print it.
pub fn creature_you_control_deals_combat_damage_to_player_for_amount(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.controller(*from) == me.controller && q.chars(*from).is(CardType::Creature) =>
        {
            Some(Fired { subject: Target::Player(*p), data: [*amount as u32, 0] })
        }
        _ => None,
    }
}

/// "Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player" (CR 510.2, 603.2, 122.1): the
/// counter is on it as it deals the damage, another kind doesn't count, and the player is the trigger's subject. Bred for the Hunt
/// prints it, and Haliya, Ascendant Cadet "whenever one or more creatures you control with +1/+1 counters on them", with
/// `sums_per_subject`: one trigger for each player damaged (CR 603.2c).
pub fn creature_you_control_with_a_plus_one_counter_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, .. } if q.obj(*from).counters(CounterKind::PlusOne) > 0 => {
            creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

/// "Whenever a creature you control with a counter on it deals combat damage to a player" (CR 510.2, 603.2, 122.1): a
/// counter of any kind on the creature as it dealt the damage. Venus, Torn Between Worlds and Phlox, Unorthodox Doctor
/// print it.
pub fn creature_you_control_with_a_counter_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, .. } if q.state().obj(*from).has_counters() => {
            creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

/// "Whenever a modified creature you control deals combat damage to a player" (CR 510.2, 603.2, 700.9): modified (a counter, an
/// Equipment, or an Aura its controller controls) as it dealt the damage. Araña, Heart of the Spider and SP//dr, Piloted by Peni
/// print it.
pub fn modified_creature_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, .. } if crate::modified::is_modified(q, *from) => creature_you_control_deals_combat_damage_to_player(q, me, event),
        _ => None,
    }
}

/// "Whenever a spell or ability you control counters a spell" (CR 701.6a, 603.2): the spell or ability whose instructions are being
/// carried out as the spell is countered (`Query::instructing`) is yours, a ward trigger's included; a spell that fails to resolve
/// with no legal target is not countered by anything. A countered ability is no countered spell, and each spell countered triggers
/// it on its own (CR 603.2c). The countered spell is the subject. Listens to `EventMask::COUNTERED`. Lullmage Mentor and Baral,
/// Chief of Compliance print it.
pub fn yours_counters_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Countered { spell } = event else { return None };
    if q.instructing().is_some_and(|item| item.controller == me.controller) { Fired::about(Target::Object(*spell)) } else { None }
}

/// "Whenever one or more [subtype]s you control deal combat damage to a player" (CR 510.2, 603.2c): the subtype is the
/// number `lands::sub` gives, read as a word of the source's own text (CR 612.2), so a text-changing effect changes it. One
/// trigger for each player the batch damaged, with that player the trigger's subject (the ability uses `sums_per_subject`).
/// Captain Janeway, Endgame (Officers) and Feline Sovereign (Cats) print it. Without `sums_per_subject` it is "whenever a
/// [subtype] you control deals combat damage to a player" (CR 603.2): one trigger for each such creature and player - Curious
/// Altisaur (Dinosaurs), Sauron, the Dark Lord (Armies) and Yuriko, the Tiger's Shadow (Ninjas).
pub fn subtype_you_control_deal_combat_damage_to_player<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if q.chars(*source).has_subtype(crate::lands::word(q, me.source, SUBTYPE)) => {
            creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

/// "Whenever one or more [subtype]s you control deal combat damage to an opponent" (CR 510.2, 603.2c, 102.3):
/// `subtype_you_control_deal_combat_damage_to_player` of a player who is an opponent of the ability's controller, so not of
/// damage redirected to that controller (Jade Monolith). Parapet Thrasher (Dragons) prints it, and Etrata, Deadly Fugitive
/// "whenever an Assassin you control deals combat damage to an opponent", without `sums_per_subject`.
pub fn subtype_you_control_deal_combat_damage_to_an_opponent<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    subtype_you_control_deal_combat_damage_to_player::<SUBTYPE>(q, me, event)
        .filter(|fired| matches!(fired.subject, Target::Player(p) if q.state().opponents(me.controller).any(|o| o == p)))
}

/// `subtype_you_control_deal_combat_damage_to_player` for an ability that refers to the creature ("whenever a Vampire you control
/// deals combat damage to a player, put a +1/+1 counter on it"): the trigger's subject is the creature that dealt the damage, one
/// trigger for each creature and player (CR 603.2). Rakish Heir and Stensia Masquerade print it.
pub fn subtype_you_control_deals_combat_damage_to_player_about_it<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    subtype_you_control_deal_combat_damage_to_player::<SUBTYPE>(q, me, event)?;
    let Event::Damage { source, .. } = event else { return None };
    Fired::about(Target::Object(*source))
}

/// "Whenever one or more Ninjas and/or Rogues you control deal combat damage to a player" (CR 510.2, 603.2c): a creature you
/// control that is a Ninja or a Rogue as it dealt the damage, one of both counting once, each word read through the words of
/// the source's text (CR 612.2). The player damaged is the trigger's subject, and `sums_per_subject` makes one trigger for
/// each player the batch damaged. Prosperous Thief ("Ninja or Rogue creatures") and Boss Uramon, Shadow's Reach print it.
pub fn ninja_or_rogue_you_control_deal_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, .. } = event else { return None };
    let words = q.words(me.source);
    let chars = q.chars(*source);
    if chars.has_subtype(words.subtype(Subtype::Ninja)) || chars.has_subtype(words.subtype(Subtype::Rogue)) {
        creature_you_control_deals_combat_damage_to_player(q, me, event)
    } else {
        None
    }
}

/// "Whenever a creature you control with flying deals combat damage to a player" (CR 510.2, 603.2, 702.9): flying as the layers
/// give it to the creature as it dealt the damage. Written with `.sums_per_subject()`, the "one or more creatures" form of Mu
/// Yanling, Wind Rider and Vulture, Feathered Fiend (CR 603.2c) triggers once for each player the batch damaged.
pub fn creature_you_control_with_flying_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, .. } if q.chars(*from).has(Keyword::Flying) => {
            creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

/// "Whenever one or more artifact creatures you control deal combat damage to a player" (CR 510.2, 603.2c): the
/// creature that dealt the damage is an artifact as the layers make it now. Written with `.sums_per_subject()`, one trigger for
/// each player the batch damaged. Thopter Spy Network and Jurati, Cordial Queen print it.
pub fn artifact_creature_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, .. } if q.chars(*from).is(CardType::Artifact) => creature_you_control_deals_combat_damage_to_player(q, me, event),
        _ => None,
    }
}

/// "Whenever you commit a crime" (CR 700.13): the ability's controller cast a spell, activated an ability or put a
/// triggered ability on the stack that targets an opponent, anything an opponent controls and/or a card in an opponent's
/// graveyard - once for that spell or ability, however many such targets it has. Magda, the Hoardmaster, Raven of Fell
/// Omens, Blood Hustler and Deepmuck Desperado print it.
pub fn you_commit_a_crime(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CrimeCommitted { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you commit a crime" as a trigger condition: `triggered(YOU_COMMIT_A_CRIME, ..)`.
pub const YOU_COMMIT_A_CRIME: Trigger = when_asked(EventMask::CRIME, you_commit_a_crime);

/// "Whenever you put one or more counters on a creature you don't control" (CR 122.6, 603.2): a placement of counters of
/// any kind by the ability's controller on a creature on the battlefield that another player controls, those it enters with
/// among them. The trigger is about that creature. Written with `.once_per_batch().batch_by_data()`, counters of several
/// kinds put on it at once are one trigger for it, and counters put on several creatures at once one for each (CR 603.2c):
/// the batch is split by the creature. Kros, Defense Contractor and Generous Patron print it.
pub fn you_put_counters_on_a_creature_you_dont_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, amount, by, types, .. }
            if *amount > 0
                && *by == me.controller
                && types.has(CardType::Creature)
                && q.is_on_battlefield(*object)
                && q.controller(*object) != me.controller =>
        {
            Some(Fired { subject: Target::Object(*object), data: [0, object.0] })
        }
        _ => None,
    }
}

/// The trigger condition of `you_put_counters_on_a_creature_you_dont_control`.
pub const YOU_PUT_COUNTERS_ON_A_CREATURE_YOU_DONT_CONTROL: Trigger = when_asked(EventMask::COUNTERS, you_put_counters_on_a_creature_you_dont_control);

/// "Whenever you face a dilemma" ("A player faces a dilemma whenever they choose one or more modes for a spell or ability", CR
/// 700.17, 601.2b, 602.2b, 603.3c): the ability's controller chose at least one mode, once however many they chose
/// (`history::faced_a_dilemma`). Choosing none is no dilemma, and a copy chooses none (CR 700.2g). Elim Garak, Simple
/// Tailor, Gabriel Lorca, Mirror Menace, Jett Reno, Problem Solver and Obsidian Order Operative print it.
pub fn you_face_a_dilemma(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if crate::history::faced_a_dilemma(event) == Some(me.controller) { Fired::PLAIN } else { None }
}

/// "Whenever you face a dilemma" as a trigger condition: `triggered(YOU_FACE_A_DILEMMA, ..)`.
pub const YOU_FACE_A_DILEMMA: Trigger = when_asked(EventMask::MODES_CHOSEN, you_face_a_dilemma);

/// "Whenever you discard a card" (CR 701.9a): each card of a discard is its own event, so the ability triggers once for
/// each card discarded, and the card, in the graveyard, is what it is about. With `.once_per_batch()` it is "whenever you
/// discard one or more cards" (CR 603.2c). Ivora, Currency Converter, Marauding Mako, Inti and Cool but Rude print it.
pub fn you_discard(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Discarded { player, card, .. } if *player == me.controller => Fired::about(Target::Object(*card)),
        _ => None,
    }
}

pub const YOU_DISCARD: Trigger = when_asked(EventMask::DISCARDED, you_discard);

/// "Whenever an opponent discards a card" (CR 701.9a, 603.2): each card of a discard is its own event, so the ability triggers once
/// for each card an opponent of its controller discards, cleanup-step discards too. The opponent who discarded is what it is about
/// ("that player", "they"), not the card. Liliana's Caress, Quest for the Nihil Stone and Entropic Battlecruiser print it.
pub fn an_opponent_discards_about_the_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Discarded { player, .. } = event else { return None };
    if q.state().opponents(me.controller).any(|o| o == *player) { Fired::about(Target::Player(*player)) } else { None }
}

/// "Whenever an opponent discards a card" as a trigger condition: `triggered(AN_OPPONENT_DISCARDS_ABOUT_THE_PLAYER, ..)`.
pub const AN_OPPONENT_DISCARDS_ABOUT_THE_PLAYER: Trigger = when_asked(EventMask::DISCARDED, an_opponent_discards_about_the_player);

/// "Whenever you discard a creature card" (CR 701.9a, 701.9c, 603.2): each card of a discard is its own event, and the card is a creature
/// card as it is where it went (a madness card in exile, a card in the graveyard); one a replacement put into a hidden zone unrevealed
/// has no characteristics, so no type (`hand::discarded_card`). The trigger is about that card (`StackItem::subject`). Hashaton,
/// Scarab's Fist and Wharf Infiltrator print it.
pub fn you_discard_a_creature_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match (event, crate::hand::discarded_card(q, event)) {
        (Event::Discarded { player, card, .. }, Some((_, Some(chars)))) if *player == me.controller && chars.is(CardType::Creature) => {
            Fired::about(Target::Object(*card))
        }
        _ => None,
    }
}

/// "Whenever you discard a creature card" as a trigger condition: `triggered(YOU_DISCARD_A_CREATURE_CARD, ..)`.
pub const YOU_DISCARD_A_CREATURE_CARD: Trigger = when_asked(EventMask::DISCARDED, you_discard_a_creature_card);

/// "Whenever you discard a nonland card" (CR 701.9a, 701.9c, 603.2): `you_discard_a_creature_card` for every card that is not a land
/// where it went; one put into a hidden zone unrevealed has no characteristics and is not known to be one. Oskar, Rubbish Reclaimer
/// prints it for each card, Conspiracy Theorist for "one or more" (`.once_per_batch()`).
pub fn you_discard_a_nonland_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match (event, crate::hand::discarded_card(q, event)) {
        (Event::Discarded { player, card, .. }, Some((_, Some(chars)))) if *player == me.controller && !chars.is(CardType::Land) => {
            Fired::about(Target::Object(*card))
        }
        _ => None,
    }
}

/// "Whenever you discard a nonland card" as a trigger condition: `triggered(YOU_DISCARD_A_NONLAND_CARD, ..)`.
pub const YOU_DISCARD_A_NONLAND_CARD: Trigger = when_asked(EventMask::DISCARDED, you_discard_a_nonland_card);

/// "Whenever you discard a land card" (CR 701.9a, 701.9c, 603.2): `you_discard_a_creature_card` for land cards, so a land creature card
/// is both. Bone Miser, Surly Badgersaur and Invasion of Kaldheim's Pyre of the World Tree print it.
pub fn you_discard_a_land_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match (event, crate::hand::discarded_card(q, event)) {
        (Event::Discarded { player, card, .. }, Some((_, Some(chars)))) if *player == me.controller && chars.is(CardType::Land) => {
            Fired::about(Target::Object(*card))
        }
        _ => None,
    }
}

/// "Whenever you discard a land card" as a trigger condition: `triggered(YOU_DISCARD_A_LAND_CARD, ..)`.
pub const YOU_DISCARD_A_LAND_CARD: Trigger = when_asked(EventMask::DISCARDED, you_discard_a_land_card);

/// "Whenever you discard a noncreature, nonland card" (CR 701.9a, 701.9c, 603.2): a card that is neither where it went; one put into
/// a hidden zone unrevealed has no characteristics and is not known to be one. Bone Miser and Surly Badgersaur print it.
pub fn you_discard_a_noncreature_nonland_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match (event, crate::hand::discarded_card(q, event)) {
        (Event::Discarded { player, card, .. }, Some((_, Some(chars))))
            if *player == me.controller && !chars.is(CardType::Creature) && !chars.is(CardType::Land) =>
        {
            Fired::about(Target::Object(*card))
        }
        _ => None,
    }
}

/// "Whenever you discard a noncreature, nonland card" as a trigger condition:
/// `triggered(YOU_DISCARD_A_NONCREATURE_NONLAND_CARD, ..)`.
pub const YOU_DISCARD_A_NONCREATURE_NONLAND_CARD: Trigger = when_asked(EventMask::DISCARDED, you_discard_a_noncreature_nonland_card);

/// The card a mill moved, and the player who milled it (the library's owner): `event` is a move with `ZoneReason::Mill`, always out of a
/// library, into a graveyard or where replacement effects sent it instead: exile (Rest in Peace), the command zone (Progenitus as a
/// commander, CR 903.9b), or its library, revealed (Darksteel Colossus). Replacing where it goes doesn't stop it from being milled
/// (the owner's ruling, 2026-12-29); only what would do something with the card later needs it in a public zone (CR 701.17c).
pub fn milled_card(event: &Event) -> Option<(ObjectId, PlayerId)> {
    match event {
        Event::ZoneChange { new, from, reason: ZoneReason::Mill, .. } => Some((*new, from.player)),
        _ => None,
    }
}

/// "Whenever a player mills a nonland card" and "whenever one or more nonland cards are milled" (CR 701.17a, 603.2c): each
/// nonland card found by `milled_card`, whoever's it was and whoever milled it. Whether it is a nonland card is judged on the
/// card in the zone it moved to. Each card is one match, so an ability without a batch rule triggers once for each (Glowing
/// One); with `sums_per_subject` (the subject is the same for all) the cards of one batch (one simultaneous mill) are one
/// triggering, each adding one to its amount (The Wise Mothman).
pub fn nonland_card_milled(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let (card, _) = milled_card(event)?;
    (!q.chars(card).is(CardType::Land)).then_some(Fired { subject: Target::None, data: [1, 0] })
}

/// A nonland card being milled as a trigger condition: `triggered(A_NONLAND_CARD_IS_MILLED, ..)`.
pub const A_NONLAND_CARD_IS_MILLED: Trigger = when_asked(EventMask::ZONE_CHANGE, nonland_card_milled);

/// "Whenever an opponent discards a card" (CR 701.9a, 603.2): each card of a discard is its own event, so the ability triggers
/// once for each card an opponent of its controller discards, and the card is what it is about. Sangromancer, Abyssal
/// Nocturnus and Nath of the Gilt-Leaf print it.
pub fn an_opponent_discards(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Discarded { player, card, .. } if *player != me.controller => Fired::about(Target::Object(*card)),
        _ => None,
    }
}

/// "Whenever an opponent discards a card" as a trigger condition: `triggered(AN_OPPONENT_DISCARDS, ..)`.
pub const AN_OPPONENT_DISCARDS: Trigger = when_asked(EventMask::DISCARDED, an_opponent_discards);

/// "Whenever a player discards a card" (CR 701.9a, 603.2): each card of a discard is its own event, whoever discards it, and
/// the ability is not about any one of them. Confessor prints it, and Hostile Investigator with `once_per_batch` ("whenever one
/// or more players discard one or more cards").
pub fn a_player_discards(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    if matches!(event, Event::Discarded { .. }) { Fired::PLAIN } else { None }
}

/// "Whenever a player discards a card" as a trigger condition: `triggered(A_PLAYER_DISCARDS, ..)`.
pub const A_PLAYER_DISCARDS: Trigger = when_asked(EventMask::DISCARDED, a_player_discards);

/// "Whenever this creature saddles a Mount or crews a Vehicle during your main phase" (CR 702.171, 702.122, 603.2): the
/// source itself is the creature that tapped to saddle or crew (`Event::Saddled`, `Event::Crewed`), in a main phase of a turn of
/// its controller's; the trigger is about the Mount or Vehicle (`StackItem::subject`). Reckless Velocitaur prints it.
pub fn this_saddles_or_crews_in_your_main_phase(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (Event::Saddled { creature, mount: permanent } | Event::Crewed { creature, vehicle: permanent, .. }) = event else { return None };
    let turn = q.state().turn;
    if *creature != me.source || turn.active != me.controller || !turn.step().is_main() {
        return None;
    }
    Fired::about(Target::Object(*permanent))
}

pub const THIS_SADDLES_OR_CREWS_IN_YOUR_MAIN_PHASE: Trigger =
    when_asked(EventMask(EventMask::SADDLED.0 | EventMask::CREWED.0), this_saddles_or_crews_in_your_main_phase);

/// "Whenever you flip a coin" (CR 705.1): any flip its controller makes, won or lost.
pub fn you_flip_a_coin(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CoinFlipped { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you exert a creature" (CR 701.43a): its controller exerts any creature, this one included, as it attacks, to pay a
/// cost or by an effect, and whoever controls that creature; not a permanent that is no creature, and not one another player
/// exerts. The exerted creature is what the ability is about. Battlefield Scavenger, Rohirrim Chargers and Resolute Survivors
/// print it.
pub fn you_exert_a_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Exerted { permanent, player } if player == me.controller && q.chars(permanent).is(CardType::Creature) => {
            Fired::about(Target::Object(permanent))
        }
        _ => None,
    }
}

pub const YOU_EXERT_A_CREATURE: Trigger = when_asked(EventMask::EXERTED, you_exert_a_creature);

/// "Whenever you win a coin flip" (CR 705.2, 705.3): a flip its controller wins, one an effect makes them win included.
pub fn you_win_a_flip(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CoinFlipped { player, result } if *player == me.controller && result.won() => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a player wins a coin flip" (CR 705.2, 603.2): a flip any player wins, whoever flipped the coin and whatever the
/// effect that made them win it; a flip that cares only about heads is won by no one (CR 705.2), so it does not trigger.
/// The ability's controller is the one who has it, not the winner: Zndrsplt, Eye of Wisdom and Okaun, Eye of Chaos print it.
pub fn a_player_wins_a_flip(_: &dyn Query, _me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CoinFlipped { result, .. } if result.won() => Fired::PLAIN,
        _ => None,
    }
}

/// The trigger event of "Whenever a player wins a coin flip" (CR 705.2): `a_player_wins_a_flip`.
pub const A_PLAYER_WINS_A_FLIP: Trigger = when_asked(EventMask::COIN_FLIPPED, a_player_wins_a_flip);

/// "Whenever you roll a die, ... the result" (CR 706.2, 603.2): `you_roll_a_die` with the die's result, after every modifier, as
/// the trigger's `data`, the bits of an `i32`: it may be below 0, and only what is made of it is 0 instead (CR 107.1b). A die
/// ignored never was rolled (CR 706.6). Priority Boarding prints it, and Vexing Puzzlebox as "one or more dice".
pub fn you_roll_a_die_with_its_result(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DieRolled { player, result, .. } if *player == me.controller => Some(Fired { subject: Target::None, data: [*result as u32, 0] }),
        _ => None,
    }
}

/// "Whenever you roll a die" (CR 706.2): a die its controller rolls, whatever its sides.
pub fn you_roll_a_die(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DieRolled { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you roll a N" (CR 706.2): a die its controller rolls whose result, the number after every modifier, is N. Text that
/// means the face the die shows says "natural" (CR 706.2), and this one does not. Complaints Clerk (1) and Dee Kay, Finder of
/// the Lost (2, 4, 6) print it.
pub fn you_roll_a<const N: u8>(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DieRolled { player, result, .. } if *player == me.controller && *result == N as i32 => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you scry" (CR 701.22, 603.2): its controller scried, once the scry was complete (CR 701.22d), whatever made
/// them. Scry 0 is no scry and does not trigger it (CR 701.22b). The scry's number and the cards looked at are the
/// trigger's `data` ("for each card looked at while scrying this way"). Arwen Undómiel, Chance-Met Elves and
/// Council's Deliberation print it.
pub fn you_scry(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Scried { player, count, looked } if player == me.controller => {
            Some(Fired { subject: Target::None, data: [count as u32, looked as u32] })
        }
        _ => None,
    }
}

/// "Whenever you scry, ... X, where X is the number of cards looked at while scrying this way" (CR 701.22, 603.2): `you_scry` with the
/// number of cards looked at (`Event::Scried`'s `looked`, not the number scried) as the amount of the event, `Fired::data`'s
/// first; a scry with an empty library triggers it with 0 (CR 701.22d). Elvish Mariner and Elminster print it.
pub fn you_scry_looking_at(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_scry(q, me, event)?;
    Some(Fired { subject: Target::None, data: [fired.data[1], 0] })
}

/// "Whenever you surveil" (CR 701.25, 603.2): its controller surveilled, once the surveil was complete (CR 701.25d).
/// Surveil 0 does not trigger it (CR 701.25c). Its `data` as `you_scry`'s. Dimir Spybug, Blood Operative and Copy
/// Catchers print it.
pub fn you_surveil(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Surveilled { player, count, looked } if player == me.controller => {
            Some(Fired { subject: Target::None, data: [count as u32, looked as u32] })
        }
        _ => None,
    }
}

/// "Whenever you scry or surveil" (CR 701.22, 701.25): either one, each scry and each surveil on its own. Planetarium of
/// Wan Shi Tong, Denzilore Fatehold and Diviner of Victory print it.
pub fn you_scry_or_surveil(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_scry(q, me, event).or_else(|| you_surveil(q, me, event))
}

/// "Whenever you proliferate" (CR 701.34a, 603.2): its controller proliferated, once for each proliferate carried out, whatever
/// was chosen, including nothing (CR 701.34a). Ezuri, Stalker of Spheres, Scheming Aspirant and Voidwing Hybrid print it.
pub fn you_proliferate(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Proliferated { player, .. } if player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a creature you control connives" (CR 701.50, 603.2): each connive on its own, once it has been carried out, even if some
/// or all of it was impossible (CR 701.50f), and never for connive 0 (CR 701.50e). The creature is the trigger's subject
/// (`Fired::about`), as it last was if it has left the battlefield (CR 701.50b). Glorious Purpose and Ultron, Unlimited print it.
pub fn creature_you_control_connives(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Connived { permanent, player } if player == me.controller && q.chars(permanent).is(CardType::Creature) => Fired::about(Target::Object(permanent)),
        _ => None,
    }
}

/// An explore by one of its controller's creatures (CR 701.44) as `Event::Explored` names it: the creature, as it last was if it has left
/// the battlefield (CR 701.44c), under the controller it had, and what the explore revealed.
fn your_creature_explored(q: &dyn Query, me: &Asker, event: &Event) -> Option<(ObjectId, ExploreReveal)> {
    match *event {
        Event::Explored { permanent, player, revealed } if player == me.controller && q.chars(permanent).is(CardType::Creature) => Some((permanent, revealed)),
        _ => None,
    }
}

/// "Whenever a creature you control explores" (CR 701.44b, 603.2): each explore on its own, once it has been carried out,
/// whether or not a card was revealed. The creature is the trigger's subject (`Fired::about`). Merfolk Cave-Diver prints it.
pub fn creature_you_control_explores(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_creature_explored(q, me, event).and_then(|(creature, _)| Fired::about(Target::Object(creature)))
}

/// "Whenever a creature you control explores a land card" (CR 701.44a-b): `creature_you_control_explores` where the card
/// revealed was a land card, judged as it was revealed. An explore of an empty library revealed none. Nicanzil, Current
/// Conductor prints it.
pub fn creature_you_control_explores_a_land_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_creature_explored(q, me, event).filter(|&(_, revealed)| revealed == ExploreReveal::Land).and_then(|(creature, _)| Fired::about(Target::Object(creature)))
}

/// "Whenever a creature you control explores a nonland card" (CR 701.44a-b): as `creature_you_control_explores_a_land_card`,
/// for a nonland card. Nicanzil, Current Conductor prints it.
pub fn creature_you_control_explores_a_nonland_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    your_creature_explored(q, me, event).filter(|&(_, revealed)| revealed == ExploreReveal::Nonland).and_then(|(creature, _)| Fired::about(Target::Object(creature)))
}

/// An activation (CR 602.2) as the event a "whenever ... activate(s) an ability" trigger sees: the object whose ability
/// it is, the player who activated it, and the ability. The object is read as it is, or as it last was if paying the cost
/// took it away (CR 113.7a, 608.2h). A mana ability's activation is one too (CR 605.3): a trigger that means only abilities that use the stack asks `ActivatedDef::is_mana_ability`.
/// Ajani Unrelenting, Burning-Tree Shaman, Harsh Mentor, Immolation Shaman and Keral Keep Disciples and Elrond, Moon-Reader ask it.
pub fn activation(q: &dyn Query, event: &Event) -> Option<(ObjectId, PlayerId, &'static ActivatedDef)> {
    let Event::AbilityActivated { source, ability, player, .. } = *event else { return None };
    q.activated_ability(ability).map(|def| (source, player, def))
}

/// "Whenever you activate a loyalty ability [of ...]" (CR 606.2, 603.2): the permanent whose loyalty ability the ability's
/// controller (`me`, CR 603.7d for a delayed one) activated, for a condition on it ("of a Chandra planeswalker"), read as it was when the costs were paid or
/// as it last was if paying them took it away. Ajani Unrelenting and Keral Keep Disciples print it.
pub fn loyalty_ability_you_activated(q: &dyn Query, me: &Asker, event: &Event) -> Option<ObjectId> {
    let (object, player, def) = activation(q, event)?;
    (def.is_loyalty_ability() && player == me.controller).then_some(object)
}

/// "Whenever you activate a loyalty ability": any permanent's, by this ability's controller (Ajani Unrelenting).
pub fn you_activate_a_loyalty_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    loyalty_ability_you_activated(q, me, event).and(Fired::PLAIN)
}

/// "Whenever you activate an exhaust ability" (CR 702.177a, 602.2, 603.2): any exhaust ability, of any permanent, that this
/// ability's controller activates. It sees the activation, so the ability has not resolved and is triggered even if it is countered
/// or its source is gone. Rangers' Refueler and Adrenaline Jockey print it.
pub fn you_activate_an_exhaust_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, player, def) = activation(q, event)?;
    if player == me.controller && def.exhaust { Fired::PLAIN } else { None }
}

/// "Whenever an opponent activates an ability of a [permanent of one of `of`] that isn't a mana ability" (CR 602.2, 603.2,
/// 605.1a): a permanent's ability (one that functions on the battlefield, not cycling from a hand or embalm from a
/// graveyard), the permanent one of those types as it was when the costs were paid, a sacrificed one as it last was on the
/// battlefield. The ability is about the activating player. Harsh Mentor and Immolation Shaman (artifact, creature or
/// land) and Runic Armasaur (creature or land) print it.
pub fn opponent_activates_ability_of_a(q: &dyn Query, me: &Asker, event: &Event, of: &[CardType]) -> Option<Fired> {
    let (object, player, def) = activation(q, event)?;
    let types = q.chars(object);
    let permanent = def.from == ZoneKind::Battlefield && of.iter().any(|&t| types.is(t));
    let opponent = q.state().opponents(me.controller).any(|p| p == player);
    if permanent && opponent && !def.is_mana_ability() { Fired::about(Target::Player(player)) } else { None }
}

/// `opponent_activates_ability_of_a` artifact, creature, or land (Harsh Mentor, Immolation Shaman).
pub fn opponent_activates_ability_of_artifact_creature_or_land(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    opponent_activates_ability_of_a(q, me, event, &[CardType::Artifact, CardType::Creature, CardType::Land])
}

/// The ability an activation put on the stack (CR 602.2a), as a `Target::Ability` naming it there, for "copy that ability"
/// (`Game::copy_ability`): the topmost activated ability of that source and ability, which, as triggers are collected the
/// moment the activation is complete (CR 602.2b, 601.2i, 603.2), is the one just activated. Rings of Brighthearth, Kurkesh,
/// Illusionist's Bracers, Battlemage's Bracers and Locus of Enlightenment copy it.
pub fn activated_ability_on_stack(q: &dyn Query, event: &Event) -> Option<Target> {
    let Event::AbilityActivated { source, ability, .. } = *event else { return None };
    q.state()
        .stack
        .iter()
        .rev()
        .find(|i| i.kind == StackKind::Activated && i.object == source && i.ability == ability)
        .map(|i| Target::Ability(i.serial))
}

/// "Whenever you activate an ability that isn't a mana ability" (CR 602.2, 605.1a, 603.2): any ability this ability's
/// controller activates that uses the stack, wherever its source is, about that ability on the stack (to copy it,
/// `activated_ability_on_stack`). Locus of Enlightenment prints it, and Rings of Brighthearth as "if it isn't a mana ability".
pub fn you_activate_a_nonmana_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, player, def) = activation(q, event)?;
    if player != me.controller || def.is_mana_ability() {
        return None;
    }
    Fired::about(activated_ability_on_stack(q, event)?)
}

/// "Whenever an ability of equipped creature is activated, if it isn't a mana ability" (CR 602.2, 605.1a, 702.6): whoever activates
/// it, about that ability on the stack. The creature is the one this Equipment is on once the costs are paid: with either of them
/// sacrificed for the cost nothing triggers (the rulings). Illusionist's Bracers and Battlemage's Bracers print it.
fn an_ability_of_equipped_creature_is_activated(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (object, _, def) = activation(q, event)?;
    if def.is_mana_ability() || q.attached_to(me.source) != Some(object) {
        return None;
    }
    Fired::about(activated_ability_on_stack(q, event)?)
}

/// "You cast a spell with {X} in its mana cost or activate an ability with {X} in its activation cost" (CR 107.3, 202.1, 602.1), about
/// that spell or ability on the stack, to copy it. An {X} in an additional cost is not in the mana cost, and an X without the
/// symbol (a loyalty cost of -X) is not {X} (the rulings); a mana ability never is on the stack (CR 605.3b), so none counts. Magus
/// Lucea Kane and Unbound Flourishing print it.
pub fn you_cast_or_activate_with_x_in_the_cost(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if let Event::SpellCast { .. } = event {
        return you_cast_a_spell_with_x_in_its_mana_cost(q, me, event);
    }
    let (_, player, def) = activation(q, event)?;
    if player != me.controller || def.cost.mana.x == 0 {
        return None;
    }
    Fired::about(activated_ability_on_stack(q, event)?)
}

/// The spell cast, who cast it and the one permanent it targets, of "casts a spell that targets only [a single permanent]" (CR
/// 115.1, 601.2c): every target the spell was announced with is that permanent, however many times it is chosen. A card in a
/// graveyard or a spell is no permanent (CR 110.1). The caller adds what the text says of the three. Leyline of Resonance, Zada,
/// Hedron Grinder, Beamsplitter Mage and Ivy, Gleeful Spellthief print it.
pub fn spell_cast_targeting_only_one_permanent(q: &dyn Query, event: &Event) -> Option<(ObjectId, PlayerId, ObjectId)> {
    let Event::SpellCast { spell, player, .. } = *event else { return None };
    let (_, only) = crate::targets::spell_targeting_only_one_object(q, spell)?;
    crate::targets::permanent(q, only).then_some((spell, player, only))
}

// --- The triggers, each with the events it listens to: `triggered(THIS_ENTERS, effect, text)` ---------------------

/// "Whenever an ability of equipped creature is activated, if it isn't a mana ability".
pub const AN_ABILITY_OF_EQUIPPED_CREATURE_IS_ACTIVATED: Trigger =
    when_asked(EventMask::ABILITY_ACTIVATED, an_ability_of_equipped_creature_is_activated);

pub const YOU_ACTIVATE_A_NONMANA_ABILITY: Trigger = when_asked(EventMask::ABILITY_ACTIVATED, you_activate_a_nonmana_ability);

/// "Whenever one or more +1/+1 counters are put on this creature" (CR 122.6, 603.2c): one trigger per event, however many
/// counters it put (the core announces only positive amounts). Emperor of Bones, Pensive Professor, Berta, Wise Extrapolator.
/// `PLUS_ONE_COUNTER_PUT_ON_THIS` asks it of each counter.
fn plus_one_counters_put_on_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::PlusOne, .. } if *object == source => Fired::PLAIN,
        _ => None,
    }
}

pub const PLUS_ONE_COUNTERS_PUT_ON_THIS: Trigger = when(EventMask::COUNTERS, plus_one_counters_put_on_this);

/// "Whenever a +1/+1 counter is put on this creature" (CR 122.6, 603.2c): once for each +1/+1 counter put on it - several
/// put at once trigger it that many times (`Trigger::each_counter`), and so do those it enters with (CR 122.6), as many as
/// the replacement effects left (CR 614.1a) - by anyone, for any reason. The rulings of Fathom Mage and Bloodcrazed Hoplite,
/// which print it; "one or more +1/+1 counters" is `PLUS_ONE_COUNTERS_PUT_ON_THIS`, once per event.
pub const PLUS_ONE_COUNTER_PUT_ON_THIS: Trigger = when(EventMask::COUNTERS, plus_one_counters_put_on_this).each_counter();

/// "Whenever day becomes night or night becomes day" (CR 732.1a): once for each change, however many permanents it turned
/// over and whatever made it, and never as the game first becomes day or night, when it was neither (their rulings). Firmament
/// Sage and Brimstone Vandal print it; Sunstreak Phoenix has it function in the graveyard (`Trigger::functions_in` of the ability).
pub const DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY: Trigger = when(EventMask::DAY_NIGHT_CHANGED, day_becomes_night_or_night_becomes_day);

/// The game went from day to night or from night to day (`DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY`).
fn day_becomes_night_or_night_becomes_day(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::DayNightChanged { .. } => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a time counter is removed from this card while it's exiled" (CR 122.1, 603.2c, 113.6): once for each time
/// counter taken off it in exile, by suspend's upkeep ability or anything else, several at once triggering it that many times
/// (`Trigger::each_counter`). It functions in exile, which is where "while it's exiled" asks the card to be. Aeon Chronicler,
/// Benalish Commander, Detritivore, Dinosaurs on a Spaceship, Fungal Behemoth and Roiling Horror print it.
pub const TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE: Trigger =
    when(EventMask::COUNTERS, time_counters_removed_from_this).functions_in(ZoneKinds::of(&[ZoneKind::Exile])).each_counter();

/// "When the last time counter is removed from this card while it's exiled" (CR 122.1, 113.6): suspend's own condition
/// (`intrinsic::last_time_counter_removed`), once however many came off together, for an ability of the card's own that functions
/// in exile beside suspend's. Veiling Oddity and Riftmarked Knight print it.
pub const LAST_TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE: Trigger =
    when(EventMask::COUNTERS, intrinsic::last_time_counter_removed).functions_in(ZoneKinds::of(&[ZoneKind::Exile]));

/// "Whenever one or more time counters are removed from this enchantment" (CR 122.1, 603.2): once for each removal event, however many
/// time counters came off together, not once per counter. Vanishing's upkeep removal comes through here too. Regenerations Restored
/// prints it.
pub const TIME_COUNTERS_REMOVED_FROM_THIS: Trigger = when(EventMask::COUNTERS, time_counters_removed_from_this);

/// Time counters came off the source (`TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE`, `TIME_COUNTERS_REMOVED_FROM_THIS`).
fn time_counters_removed_from_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersRemoved { object, kind: CounterKind::Time, .. } if *object == source => Fired::PLAIN,
        _ => None,
    }
}
pub const THIS_ENTERS: Trigger = when(EventMask::ZONE_CHANGE, this_enters);
pub const THIS_ENTERS_FROM_A_GRAVEYARD: Trigger = when(EventMask::ZONE_CHANGE, this_enters_from_a_graveyard);
pub const THIS_ENTERS_UNTAPPED: Trigger = when(EventMask::ZONE_CHANGE, this_enters_untapped);
pub const THIS_BECOMES_TAPPED: Trigger = when(EventMask::TAPPED, this_becomes_tapped);
pub const THIS_BECOMES_UNTAPPED: Trigger = when(EventMask::UNTAPPED, this_becomes_untapped);
pub const THIS_BECOMES_MONSTROUS: Trigger = when(EventMask::MONSTROUS, this_becomes_monstrous);
pub const ATTACHED_PERMANENT_BECOMES_TAPPED: Trigger = when(EventMask::TAPPED, attached_permanent_becomes_tapped);
pub const YOU_TAP_AN_UNTAPPED_CREATURE_AN_OPPONENT_CONTROLS: Trigger =
    when_asked(EventMask::TAPPED, you_tap_an_untapped_creature_an_opponent_controls);
pub const THIS_ENTERS_IF_IT_WAS_CAST: Trigger = when(EventMask::ZONE_CHANGE, this_enters_if_it_was_cast);
pub const LANDFALL: Trigger = when_asked(EventMask::ZONE_CHANGE, landfall);
pub const LANDFALL_ABOUT_THAT_LAND: Trigger = when_asked(EventMask::ZONE_CHANGE, landfall_about_that_land);
pub const YOU_UNLOCK_THIS_RIGHT_DOOR: Trigger = when(EventMask::DOOR_UNLOCKED, you_unlock_this_right_door);
pub const YOU_UNLOCK_THIS_LEFT_DOOR: Trigger = when(EventMask::DOOR_UNLOCKED, you_unlock_this_left_door);
pub const EERIE: Trigger = when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DOOR_UNLOCKED.0), eerie);
pub const ENCHANTMENT_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, enchantment_you_control_enters);
pub const YOU_SCRY: Trigger = when_asked(EventMask::SCRIED, you_scry);
pub const YOU_SURVEIL: Trigger = when_asked(EventMask::SURVEILLED, you_surveil);
pub const YOU_SCRY_OR_SURVEIL: Trigger = when_asked(EventMask(EventMask::SCRIED.0 | EventMask::SURVEILLED.0), you_scry_or_surveil);
pub const YOU_PROLIFERATE: Trigger = when_asked(EventMask::PROLIFERATED, you_proliferate);
pub const CREATURE_YOU_CONTROL_CONNIVES: Trigger = when_asked(EventMask::CONNIVED, creature_you_control_connives);
pub const CREATURE_YOU_CONTROL_EXPLORES: Trigger = when_asked(EventMask::EXPLORED, creature_you_control_explores);
pub const CREATURE_YOU_CONTROL_EXPLORES_A_LAND_CARD: Trigger = when_asked(EventMask::EXPLORED, creature_you_control_explores_a_land_card);
pub const CREATURE_YOU_CONTROL_EXPLORES_A_NONLAND_CARD: Trigger = when_asked(EventMask::EXPLORED, creature_you_control_explores_a_nonland_card);
pub const YOU_DRAW_A_CARD: Trigger = when_asked(EventMask::DREW, you_draw_a_card);
pub const AN_OPPONENT_DRAWS_A_CARD: Trigger = when_asked(EventMask::DREW, an_opponent_draws_a_card);
pub const A_PLAYER_DRAWS_A_CARD: Trigger = when_asked(EventMask::DREW, a_player_draws_a_card);
pub const YOU_GAIN_LIFE: Trigger = when_asked(EventMask::LIFE_CHANGE, you_gain_life);
pub const YOU_LOSE_LIFE: Trigger = when_asked(EventMask::LIFE_CHANGE, you_lose_life);
pub const YOU_GAIN_OR_LOSE_LIFE: Trigger = when_asked(EventMask::LIFE_CHANGE, you_gain_or_lose_life);
/// "Whenever you complete a dungeon" (`you_complete_a_dungeon`).
pub const YOU_COMPLETE_A_DUNGEON: Trigger = when_asked(EventMask::DUNGEON_COMPLETED, you_complete_a_dungeon);
/// "Whenever you get one or more {E}" (`you_get_energy`).
pub const YOU_GET_ENERGY: Trigger = when_asked(EventMask::PLAYER_COUNTERS, you_get_energy);
/// "Whenever you put one or more +1/+1 counters on this creature" (`you_put_plus_one_counters_on_this`).
pub const YOU_PUT_PLUS_ONE_COUNTERS_ON_THIS: Trigger = when_asked(EventMask::COUNTERS, you_put_plus_one_counters_on_this);
/// "When you cast this spell": functions from the stack (CR 113.6k, `when_this_spell_is_cast`).
pub const CAST_THIS_SPELL: Trigger = when_this_spell_is_cast(cast_this_spell);
/// "Whenever you cast a spell with {X} in its mana cost" (`you_cast_a_spell_with_x_in_its_mana_cost`).
pub const YOU_CAST_A_SPELL_WITH_X_IN_ITS_MANA_COST: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_a_spell_with_x_in_its_mana_cost);

/// "When this card is put into a graveyard from anywhere" (CR 603.6c): its own move into a graveyard, from any zone, which
/// can't trigger from the battlefield, so it functions from the graveyard it has just reached (CR 113.6k) - and as "from
/// anywhere" it is never a leaves-the-battlefield ability, even from the battlefield (CR 603.6c, `read_zone_words`).
/// Emrakul, the Aeons Torn and Worldspine Wurm print it.
pub const PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE: Trigger =
    when(EventMask::ZONE_CHANGE, put_into_a_graveyard_from_anywhere).functions_in(IN_A_GRAVEYARD);

fn put_into_a_graveyard_from_anywhere(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if *new == source && to.is(ZoneKind::Graveyard) => Fired::PLAIN,
        _ => None,
    }
}

/// "When this card is put into your graveyard from your library" (CR 603.6): its own
/// move from its owner's library to its owner's graveyard, milled or otherwise, which can't trigger from the battlefield,
/// so it functions from the graveyard it has just reached (CR 113.6k). Creeping Chill, Gaea's Blessing and Narcomoeba
/// print it.
pub const PUT_INTO_YOUR_GRAVEYARD_FROM_YOUR_LIBRARY: Trigger =
    when(EventMask::ZONE_CHANGE, put_into_your_graveyard_from_your_library).functions_in(IN_A_GRAVEYARD);

fn put_into_your_graveyard_from_your_library(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, .. }
            if *new == source && *from == Zone::library(q.obj(*new).owner) && *to == Zone::graveyard(q.obj(*new).owner) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}
pub const MAGECRAFT: Trigger = when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::COPIED.0), you_cast_or_copy_instant_or_sorcery);
/// `MAGECRAFT` for an ability that speaks of "that spell" (CR 207.2c, 603.2, 707.10): the spell cast, or the copy made, rides along as
/// the trigger's subject. Deekah, Fractal Theorist, Prismari Apprentice and Zaffai, Thunder Conductor print it.
pub const MAGECRAFT_ABOUT_THAT_SPELL: Trigger =
    when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::COPIED.0), you_cast_or_copy_instant_or_sorcery_about_it);

fn you_cast_or_copy_instant_or_sorcery_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match instant_or_sorcery_cast_or_copied(q, event) {
        Some((spell, player)) if player == me.controller => Fired::about(Target::Object(spell)),
        _ => None,
    }
}

pub const THIS_ATTACKS_OR_BLOCKS: Trigger = when(EventMask(EventMask::ATTACKS.0 | EventMask::BLOCKS.0), this_attacks_or_blocks);
pub const ENCHANTED_CREATURE_ATTACKS_OR_BLOCKS: Trigger = when(EventMask(EventMask::ATTACKS.0 | EventMask::BLOCKS.0), enchanted_creature_attacks_or_blocks);
pub const A_SOURCE_DEALS_DAMAGE_TO_THIS: Trigger = when(EventMask::DAMAGE, a_source_deals_damage_to_this);
/// `THIS_DEALT_DAMAGE` by another name.
pub const THIS_TAKES_DAMAGE: Trigger = THIS_DEALT_DAMAGE;
pub const DEALS_COMBAT_DAMAGE_TO_A_CREATURE: Trigger = when(EventMask::DAMAGE, deals_combat_damage_to_a_creature);
/// "Whenever this creature deals combat damage", to anything, `this_deals_combat_damage`: one trigger for all it deals at once
/// (`Trigger::all_it_deals`).
pub const THIS_DEALS_COMBAT_DAMAGE: Trigger = when(EventMask::DAMAGE, this_deals_combat_damage).all_it_deals();
/// "Whenever this creature deals damage", to anything and in combat or not, `this_deals_damage`: one trigger for all it deals at once
/// (`Trigger::all_it_deals`), with the amounts added up.
pub const THIS_DEALS_DAMAGE: Trigger = when(EventMask::DAMAGE, this_deals_damage).all_it_deals();
/// "Whenever equipped creature deals combat damage", to anything, `equipped_creature_deals_combat_damage`: one trigger for all it deals
/// at once (`Trigger::all_it_deals`).
pub const EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE: Trigger = when(EventMask::DAMAGE, equipped_creature_deals_combat_damage).all_it_deals();
/// "Whenever a creature you control deals combat damage", to anything, `creature_you_control_deals_combat_damage`: one trigger for each
/// creature, for all it deals at once (`Trigger::all_it_deals`).
pub const CREATURE_YOU_CONTROL_DEALS_COMBAT_DAMAGE: Trigger =
    when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage).all_it_deals();
pub const THIS_ATTACKS: Trigger = when(EventMask::ATTACKS, this_attacks);
/// "Whenever this creature attacks" with the attacking creature as the subject: see `this_attacks_subject`.
pub const THIS_ATTACKS_SUBJECT: Trigger = when(EventMask::ATTACKS, this_attacks_subject);
/// "Whenever this creature blocks" (`this_blocks`).
pub const THIS_BLOCKS: Trigger = when(EventMask::BLOCKS, this_blocks);
pub const THIS_ATTACKS_ALONE: Trigger = when(EventMask::ATTACKS, this_attacks_alone);
pub const CREATURE_YOU_CONTROL_ATTACKS_ALONE: Trigger = when_asked(EventMask::ATTACKS, creature_you_control_attacks_alone);
pub const SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE: Trigger =
    when_asked(EventMask::ATTACKS, samurai_or_warrior_you_control_attacks_alone);
pub const EQUIPPED_CREATURE_ATTACKS_ALONE: Trigger = when(EventMask::ATTACKS, equipped_creature_attacks_alone);
/// "Whenever this [permanent] becomes the target of a spell or ability an opponent controls" (CR 603.2): the event ward
/// triggers on (CR 702.21a), once each time it becomes a target; its subject is what targeted it. Old Fat Spider and Ruric Thar,
/// Biomagus print it.
pub const THIS_BECOMES_THE_TARGET_OF_AN_OPPONENTS_SPELL_OR_ABILITY: Trigger = when(EventMask::BECAME_TARGET, intrinsic::ward_matches);

/// "Whenever a player casts their second spell each turn" (CR 601.2i, 603.2): any player's, counted from the turn's start
/// (`Event::SpellCast::nth`), so the spells cast before the permanent arrived count too. Ledger Shredder and Hearthborn
/// Battler print it.
fn a_player_casts_their_second_spell(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { nth: 2, .. } => Fired::PLAIN,
        _ => None,
    }
}

pub const A_PLAYER_CASTS_THEIR_SECOND_SPELL: Trigger = when(EventMask::SPELL_CAST, a_player_casts_their_second_spell);

/// "Whenever an opponent casts their second spell each turn" (CR 601.2i, 603.2): an opponent of this ability's controller
/// (CR 102.2, 102.3) casting the second spell they cast this turn, counted from the turn's start (`Event::SpellCast::nth`), so the
/// spells cast before the permanent arrived count too, and so do those countered since (Trouble in Pairs's rulings); a copy
/// is not cast (CR 707.10). Once for each opponent, since each has a second spell of their own. Howling Moon, Kraum,
/// Ludevic's Opus, Mangara, the Diplomat, Monologue Tax and Trouble in Pairs print it.
pub fn an_opponent_casts_their_second_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, nth: 2, .. } if q.state().opponents(me.controller).any(|o| o == *player) => Fired::PLAIN,
        _ => None,
    }
}

pub const AN_OPPONENT_CASTS_THEIR_SECOND_SPELL: Trigger = when_asked(EventMask::SPELL_CAST, an_opponent_casts_their_second_spell);

/// "Whenever you cast your Nth spell each turn" (CR 601.2i, 603.2): the source's controller's, counted from the turn's start
/// (`Event::SpellCast::nth`), so the spells cast before the permanent arrived count too. The spell is the subject, for "that
/// spell". Flurry's second spell (Breeches, the Blastmaker, Cori-Steel Cutter) and Emeritus of Conflict's third print it.
fn you_cast_your_nth_spell<const N: u32>(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, nth, .. } if *nth == N && *player == q.controller(source) => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Whenever the Nth spell of a turn is cast" (CR 601.2i, 603.2): the turn's casts of every player counted together, those made
/// before this permanent was on the battlefield among them; a copy of a spell is not cast (CR 707.10). Which one it was is read
/// from the spell's own place among them, so spells cast one after another within one resolution are told apart. The trigger is
/// about the spell.
fn nth_spell_of_a_turn_is_cast<const N: usize>(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.history().casts().position(|cast| cast.spell == *spell) == Some(N - 1) => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Whenever the fourth spell of a turn is cast" (CR 601.2i, 603.2), whoever cast it and the three before. Erayo, Soratami Ascendant
/// prints it.
pub const FOURTH_SPELL_OF_A_TURN_IS_CAST: Trigger = when(EventMask::SPELL_CAST, nth_spell_of_a_turn_is_cast::<4>);

fn an_opponent_casts_their_first_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, nth: 1, .. } if an_opponent_casts_a_spell(q, me, event).is_some() => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Whenever an opponent casts their first spell each turn" (CR 601.2i, 603.2): the first one that opponent casts in a turn, each
/// opponent's own and in anyone's turn, whether or not this permanent was there to see it - after one it missed, no other of theirs
/// that turn is their first. The trigger is about the spell ("that spell"). Erayo's Essence prints it.
pub const AN_OPPONENT_CASTS_THEIR_FIRST_SPELL: Trigger = when_asked(EventMask::SPELL_CAST, an_opponent_casts_their_first_spell);

pub const YOU_CAST_YOUR_SECOND_SPELL: Trigger = when(EventMask::SPELL_CAST, you_cast_your_nth_spell::<2>);
pub const YOU_CAST_YOUR_THIRD_SPELL: Trigger = when(EventMask::SPELL_CAST, you_cast_your_nth_spell::<3>);

/// "Whenever you cast your first spell each turn" (CR 603.2, 601.2i): the first spell its controller has cast this turn, one cast
/// before this came to the battlefield included (so never the turn it was itself cast: it was the first spell, and was on the
/// stack, `cost_reduction::first_spell_you_cast_this_turn`). The spell is the subject (`Fired::about`), for "that spell" and its
/// mana value. Rodeo Pyromancers' mana and Rashmi, Eternities Crafter's reveal print it.
pub fn first_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && crate::cost_reduction::first_spell_you_cast_this_turn(q, *spell, *player, |_| true) =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

pub const YOU_CAST_YOUR_FIRST_SPELL: Trigger = when_asked(EventMask::SPELL_CAST, first_spell_you_cast);

/// "Whenever you cast your first spell with {X} in its mana cost each turn" (CR 603.2, 601.2i):
/// `you_cast_a_spell_with_x_in_its_mana_cost`, of the first such spell of the turn
/// (`cost_reduction::first_spell_with_x_you_cast_this_turn`). The spell is the subject. Lattice Library, Nev, the Practical
/// Dean, Owlin Spiralmancer and Zimone, Infinite Analyst print it.
pub fn first_spell_with_x_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_cast_a_spell_with_x_in_its_mana_cost(q, me, event)?;
    crate::cost_reduction::first_spell_with_x_you_cast_this_turn(q, fired.subject.object()?, me.controller).then_some(fired)
}

pub const YOU_CAST_YOUR_FIRST_SPELL_WITH_X: Trigger = when_asked(EventMask::SPELL_CAST, first_spell_with_x_you_cast);

/// "Whenever you cast your first instant or sorcery spell each turn" (CR 603.2, 601.2i): an instant or sorcery its controller casts, no
/// other one of either type having been cast by them this turn, one cast before this came to the battlefield included. Creature spells
/// and other players' spells do not count, nor does a copy (CR 707.10). The spell is the subject. Aquatic Alchemist and Double Vision
/// print it.
pub fn first_instant_or_sorcery_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_cast_instant_or_sorcery(q, me, event)?;
    let spell = fired.subject.object()?;
    let instant_or_sorcery = |chars: &Chars| chars.is(CardType::Instant) || chars.is(CardType::Sorcery);
    crate::cost_reduction::first_spell_you_cast_this_turn(q, spell, me.controller, instant_or_sorcery).then_some(fired)
}

pub const YOU_CAST_YOUR_FIRST_INSTANT_OR_SORCERY: Trigger = when_asked(EventMask::SPELL_CAST, first_instant_or_sorcery_you_cast);
pub const THIS_ENTERS_OR_YOU_SACRIFICE_IT: Trigger = when_asked(EventMask::ZONE_CHANGE, this_enters_or_you_sacrifice_it);
pub const THIS_ENTERS_OR_DEALS_COMBAT_DAMAGE_TO_PLAYER: Trigger =
    when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DAMAGE.0), this_enters_or_deals_combat_damage_to_player);
pub const YOU_SACRIFICE_THIS: Trigger = when_asked(EventMask::ZONE_CHANGE, you_sacrifice_this);
/// "When you cast this spell and whenever this creature attacks" (CR 603.2, 113.6k): one ability with two trigger conditions, the first
/// functioning from the stack and the second from the battlefield. Cityscape Leveler and Titans' Vanguard print it.
fn cast_this_spell_or_this_attacks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    cast_this_spell(q, source, event).or_else(|| this_attacks(q, source, event))
}
pub const CAST_THIS_SPELL_OR_THIS_ATTACKS: Trigger = when(EventMask(EventMask::SPELL_CAST.0 | EventMask::ATTACKS.0), cast_this_spell_or_this_attacks)
    .functions_in(ZoneKinds(ON_THE_STACK.0 | ON_THE_BATTLEFIELD.0));
/// "When you cast or cycle this card" (CR 603.2, 702.29c, 113.6k): one ability with two trigger conditions, the first functioning
/// from the stack and the second from whatever zone the cycled card winds up in. Drownyard Lurker and Warped Tusker print it.
fn you_cast_or_cycle_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    cast_this_spell(q, me.source, event).or_else(|| you_cycle_this_card(q, me, event))
}
pub const YOU_CAST_OR_CYCLE_THIS: Trigger = when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::CYCLED.0), you_cast_or_cycle_this)
    .functions_in(ZoneKinds(ON_THE_STACK.0 | WHERE_A_DISCARD_ENDS.0));
pub const THIS_ENTERS_OR_ATTACKS: Trigger = when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::ATTACKS.0), this_enters_or_attacks);
pub const THIS_ENTERS_OR_BECOMES_MONSTROUS: Trigger =
    when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::MONSTROUS.0), this_enters_or_becomes_monstrous);
pub const THIS_ATTACKS_DEFENDER: Trigger = when(EventMask::ATTACKS, this_attacks_defender);
pub const EQUIPPED_CREATURE_ATTACKS: Trigger = when(EventMask::ATTACKS, equipped_creature_attacks);
pub const ATTACHED_CREATURE_ATTACKS_SUBJECT: Trigger = when(EventMask::ATTACKS, attached_creature_attacks_subject);
pub const EQUIPPED_CREATURE_ATTACKS_SUBJECT: Trigger = ATTACHED_CREATURE_ATTACKS_SUBJECT;
pub const THIS_OR_EQUIPPED_CREATURE_ATTACKS: Trigger = when(EventMask::ATTACKS, this_or_equipped_creature_attacks);
pub const THIS_OR_EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER: Trigger =
    when(EventMask::DAMAGE, this_or_equipped_creature_deals_combat_damage_to_player);
pub const EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT: Trigger =
    when(EventMask::DAMAGE, equipped_creature_deals_combat_damage_to_player_event);
pub const EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER: Trigger = EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
pub const ENCHANTED_PLAYER_ATTACKED: Trigger = when(EventMask::ATTACKS, enchanted_player_attacked);
pub const PLAYER_ATTACKS_ENCHANTED_PLAYER: Trigger = when(EventMask::ATTACKS, player_attacks_enchanted_player);
pub const YOU_ATTACK_A_PLAYER: Trigger = when_asked(EventMask::ATTACKS, you_attack_a_player);
pub const YOU_ATTACK: Trigger = when_asked(EventMask::ATTACKERS_DECLARED, you_attack);
pub const INSTANT_OR_SORCERY_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_instant_or_sorcery);
pub const YOU_CAST_A_SPELL: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_a_spell);
pub const YOU_PLAY_A_LAND: Trigger = when_asked(EventMask::LAND_PLAYED, you_play_a_land);
pub const YOU_PLAY_A_CARD: Trigger = when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), you_play_a_card);

/// "Whenever you play a land or cast a spell" (CR 305.1, 601.2a, 603.2): a land its controller played, or a spell they cast (a copy that is
/// not cast does not count). The Endstone and Infernal Sovereign print it.
pub const YOU_PLAY_A_LAND_OR_CAST_A_SPELL: Trigger =
    when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), |q, me, event| you_play_a_land(q, me, event).or_else(|| you_cast_a_spell(q, me, event)));

pub const AN_OPPONENT_PLAYS_A_LAND: Trigger = when_asked(EventMask::LAND_PLAYED, an_opponent_plays_a_land);
pub const A_PLAYER_PLAYS_A_LAND: Trigger = when_asked(EventMask::LAND_PLAYED, a_player_plays_a_land);

/// "Whenever you cast a spell you don't own" (CR 603.2, 108.3): the spell's owner is not the player who cast it, whatever zone it
/// was cast from or how it came to be theirs to cast. Nita, Forum Conciliator and Vaan, Street Thief print it.
pub fn you_cast_a_spell_you_dont_own(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.obj(*spell).owner != me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub const YOU_CAST_A_SPELL_YOU_DONT_OWN: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_a_spell_you_dont_own);
pub const YOU_CAST_A_SPELL_WITH_MANA_VALUE_4_OR_GREATER: Trigger =
    when_asked(EventMask::SPELL_CAST, you_cast_a_spell_with_mana_value_at_least::<4>);
pub const THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY: Trigger = when(EventMask::BECAME_TARGET, this_becomes_the_target);
pub const NONCREATURE_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, noncreature_spell_you_cast);
pub const NONCREATURE_SPELL_YOU_CAST_ABOUT_IT: Trigger = when_asked(EventMask::SPELL_CAST, noncreature_spell_you_cast_about_it);
pub const YOU_CAST_A_SPELL_FROM_EXILE: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_a_spell_from_exile);
pub const YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_a_spell_from_outside_your_hand);
pub const THIS_DIES: Trigger = when(EventMask::ZONE_CHANGE, this_dies);
pub const THIS_DIES_OR_IS_EXILED: Trigger = when(EventMask::ZONE_CHANGE, this_dies_or_is_exiled);
pub const CREATURE_DEALT_DAMAGE_BY_THIS_DIES: Trigger = when_asked(EventMask::ZONE_CHANGE, creature_dealt_damage_by_this_dies);
pub const THIS_ENTERS_OR_DIES: Trigger = when(EventMask::ZONE_CHANGE, this_enters_or_dies);
pub const ATTACHED_CREATURE_DIES: Trigger = when(EventMask::ZONE_CHANGE, attached_creature_dies);
pub const ATTACHED_CREATURE_DIES_ABOUT_IT: Trigger = when(EventMask::ZONE_CHANGE, attached_creature_dies_about_it);

/// "Whenever enchanted creature deals damage" (CR 603.2, 303.4b): any damage, combat or not, to a creature, a player or
/// anything else, by the permanent the source is attached to - not by the spell that permanent once was. The trigger is about
/// that creature, with `[0, the creature]` as its data. Its ability takes `.damage_amount()` for "that much", and damage dealt to
/// several recipients at once is one trigger for all of it (`Trigger::all_it_deals`). Spirit Link, Spirit Loop and Vampiric Link
/// print it.
pub fn enchanted_creature_deals_damage(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, .. } = event else { return None };
    let source = *source;
    if !q.state().obj(source).zone.is(ZoneKind::Stack) && q.state().obj(asker.source).attached_to == Some(source) {
        return Some(Fired { subject: Target::Object(source), data: [0, source.0] });
    }
    None
}
pub const ENCHANTED_CREATURE_DEALS_DAMAGE: Trigger = when_asked(EventMask::DAMAGE, enchanted_creature_deals_damage).all_it_deals();

/// "Whenever enchanted creature deals combat damage to a player" (CR 510.2, 603.2c): more than 0 combat damage from the
/// permanent the source is attached to, whoever controls either. The creature is the trigger's subject, "it" and "its
/// controller", fixed as it triggers, so the source moving afterwards changes nothing. Breath of Fury, Celestial Mantle
/// and Foot Chopper ("equipped creature", "it") print it.
pub fn enchanted_creature_deals_combat_damage_to_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.attached_to(source) == Some(*dealer) =>
        {
            Fired::about(Target::Object(*dealer))
        }
        _ => None,
    }
}
pub const ENCHANTED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER: Trigger = when(EventMask::DAMAGE, enchanted_creature_deals_combat_damage_to_player);
pub const THIS_LEAVES: Trigger = when(EventMask::ZONE_CHANGE, this_leaves);
pub const YOU_LOSE_CONTROL_OF_THIS: Trigger =
    when_asked(EventMask(EventMask::CONTROL_CHANGED.0 | EventMask::ZONE_CHANGE.0), you_lose_control_of_this);
pub const AN_OPPONENT_DRAWS_THEIR_SECOND_CARD: Trigger = when_asked(EventMask::DREW, an_opponent_draws_their_second_card);
pub const A_PLAYER_DRAWS_THEIR_SECOND_CARD: Trigger = when(EventMask::DREW, a_player_draws_their_second_card);
pub const YOU_DRAW_YOUR_SECOND_CARD: Trigger = when_asked(EventMask::DREW, you_draw_your_second_card);
pub const YOU_DRAW_YOUR_THIRD_CARD: Trigger = when_asked(EventMask::DREW, you_draw_your_third_card);
pub const CHOSEN_PLAYERS_UPKEEP: Trigger = when_asked(EventMask::STEP_BEGAN, chosen_players_upkeep);
pub const YOUR_UPKEEP: Trigger = when_asked(EventMask::STEP_BEGAN, your_upkeep);
pub const THIS_ENTERS_OR_YOUR_UPKEEP: Trigger = when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::STEP_BEGAN.0), this_enters_or_your_upkeep);
pub const THIS_ENTERS_OR_YOUR_FIRST_MAIN_PHASE: Trigger =
    when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::STEP_BEGAN.0), this_enters_or_your_first_main_phase);
pub const YOUR_DRAW_STEP: Trigger = when_asked(EventMask::STEP_BEGAN, your_draw_step);
pub const EACH_OPPONENTS_DRAW_STEP: Trigger = when_asked(EventMask::STEP_BEGAN, each_opponents_draw_step);
pub const YOUR_FIRST_MAIN_PHASE: Trigger = when_asked(EventMask::STEP_BEGAN, your_first_main_phase);
pub const YOUR_SECOND_MAIN_PHASE: Trigger = when_asked(EventMask::STEP_BEGAN, your_second_main_phase);
pub const EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES: Trigger = when_asked(EventMask::STEP_BEGAN, each_of_your_postcombat_main_phases);
pub const EACH_OF_YOUR_MAIN_PHASES: Trigger = when_asked(EventMask::STEP_BEGAN, each_of_your_main_phases);
pub const EACH_OPPONENTS_UPKEEP: Trigger = when_asked(EventMask::STEP_BEGAN, each_opponents_upkeep);
pub const EACH_OPPONENTS_END_STEP: Trigger = when_asked(EventMask::STEP_BEGAN, each_opponents_end_step);
pub const BEGINNING_OF_YOUR_COMBAT: Trigger = when_asked(EventMask::STEP_BEGAN, beginning_of_your_combat);
pub const YOUR_END_STEP: Trigger = when_asked(EventMask::STEP_BEGAN, your_end_step);
pub const ENCHANTED_PERMANENTS_CONTROLLERS_UPKEEP: Trigger = when(EventMask::STEP_BEGAN, enchanted_permanents_controllers_upkeep);
pub const ENCHANTED_PERMANENTS_CONTROLLERS_UPKEEP_HOST: Trigger = when(EventMask::STEP_BEGAN, enchanted_permanents_controllers_upkeep_host);
pub const EACH_UPKEEP: Trigger = when(EventMask::STEP_BEGAN, each_upkeep);
pub const EACH_PLAYERS_UPKEEP: Trigger = when(EventMask::STEP_BEGAN, each_players_upkeep);
pub const EACH_PLAYERS_DRAW_STEP: Trigger = when(EventMask::STEP_BEGAN, each_players_draw_step);
pub const EACH_PLAYERS_FIRST_MAIN_PHASE: Trigger = when(EventMask::STEP_BEGAN, each_players_first_main_phase);
pub const EACH_PLAYERS_END_STEP: Trigger = when(EventMask::STEP_BEGAN, each_players_end_step);
pub const EACH_PLAYERS_BEGINNING_OF_COMBAT: Trigger = when(EventMask::STEP_BEGAN, each_players_beginning_of_combat);
pub const EACH_OPPONENTS_BEGINNING_OF_COMBAT: Trigger = when_asked(EventMask::STEP_BEGAN, each_opponents_beginning_of_combat);
pub const EACH_BEGINNING_OF_COMBAT: Trigger = when(EventMask::STEP_BEGAN, each_beginning_of_combat);
pub const EACH_END_STEP: Trigger = when(EventMask::STEP_BEGAN, each_end_step);
pub const END_OF_COMBAT: Trigger = when(EventMask::STEP_BEGAN, end_of_combat);
pub const CREATURE_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, creature_you_control_enters);
pub const CREATURE_WITH_POWER_FOUR_OR_MORE_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, creature_you_control_with_power_at_least_enters::<4>);
pub const CREATURE_YOU_CONTROL_ATTACKS: Trigger = when_asked(EventMask::ATTACKS, creature_you_control_attacks);

/// "Whenever an artifact an opponent controls is put into a graveyard from the battlefield" (CR 603.10a, 603.2): looked back on,
/// the artifact as it last was on the battlefield, under the controller it last had, not its owner; a token too. That player is the
/// trigger's subject ("that player"). Kibo, Uktabi Prince, Sardian Avenger and Pain Distributor print it.
pub fn artifact_an_opponent_controls_is_put_into_a_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.chars(*old).is(CardType::Artifact) && q.obj(*old).controller != me.controller =>
        {
            Fired::about(Target::Player(q.obj(*old).controller))
        }
        _ => None,
    }
}

pub const AN_ARTIFACT_AN_OPPONENT_CONTROLS_IS_PUT_INTO_A_GRAVEYARD: Trigger =
    when_asked(EventMask::ZONE_CHANGE, artifact_an_opponent_controls_is_put_into_a_graveyard);

/// "Whenever a commander you control enters or attacks" (CR 603.2, 903.3): a permanent that is a player's designated commander
/// (`Obj::commander`, which follows the card between zones and that no copy ever receives, CR 707.2) entering the battlefield under
/// this ability's controller, or attacking. The commander is the trigger's subject, so "put a +1/+1 counter on it" reads it. Janice
/// Rand, Essential Aide and Norn's Choirmaster print it.
pub fn commander_you_control_enters_or_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.obj(*new).commander =>
        {
            Fired::about(Target::Object(*new))
        }
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && q.obj(*attacker).commander => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub const COMMANDER_YOU_CONTROL_ENTERS_OR_ATTACKS: Trigger =
    when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::ATTACKS.0), commander_you_control_enters_or_attacks);

/// "Whenever your commander enters or attacks" (CR 603.2, 903.3): a commander this ability's controller owns (`Obj::commander`),
/// whoever controls it, entering the battlefield or attacking. Another player's commander under your control does not count, and
/// yours under another's control does (the Tome of Legends ruling). Tome of Legends and Vivi's Persistence print it.
pub fn your_commander_enters_or_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let yours = |id: ObjectId| q.obj(id).commander && q.obj(id).owner == me.controller;
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && yours(*new) => Fired::about(Target::Object(*new)),
        Event::Attacks { attacker, .. } if yours(*attacker) => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

pub const YOUR_COMMANDER_ENTERS_OR_ATTACKS: Trigger =
    when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::ATTACKS.0), your_commander_enters_or_attacks);

/// "Whenever two or more creatures you control attack a player" (CR 508.1b, 508.3, 603.2c): as `you_attack_a_player`, once
/// for each player attacked, but only for one that two or more of this controller's creatures were declared attacking. A creature
/// attacking a planeswalker or battle is not attacking a player, and one put onto the battlefield attacking was never declared
/// (CR 508.4). Landroval, Horizon Witness and Horn of the Mark print it.
pub fn two_or_more_creatures_you_control_attack_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_attack_a_player(q, me, event)?;
    (q.state().attackers.iter().filter(|a| a.target == fired.subject).count() >= 2).then_some(fired)
}

pub const TWO_OR_MORE_CREATURES_YOU_CONTROL_ATTACK_A_PLAYER: Trigger =
    when_asked(EventMask::ATTACKS, two_or_more_creatures_you_control_attack_a_player);
/// "Whenever a Dragon you control enters" (CR 603.6a). Sarkhan, Dragon Ascendant and Roiling Dragonstorm print it.
pub const DRAGON_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, of_subtype_you_control_enters::<{ crate::lands::sub(Subtype::Dragon) }>);
/// "When a Cartouche you control enters" (CR 603.6a). The five Trials (Trial of Ambition, Knowledge, Solidarity, Strength and Zeal) print it.
pub const CARTOUCHE_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, of_subtype_you_control_enters::<{ crate::lands::sub(Subtype::Cartouche) }>);
/// "Whenever a Vehicle you control enters" (CR 603.6a): about the Vehicle that entered. Kolodin, Triumph Caster and Miles "Tails" Prower
/// print it.
pub const VEHICLE_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, of_subtype_you_control_enters::<{ crate::lands::sub(Subtype::Vehicle) }>);
pub const OPPONENTS_CREATURE_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, opponents_creature_enters);
pub const LEGENDARY_CREATURE_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, legendary_creature_you_control_enters);

/// "Whenever [this permanent] or another nontoken legendary permanent you control enters" (CR 603.6a): the permanent itself
/// entering the battlefield, whatever it is (a token copy of it included, and it needs no nontoken or legendary check of its
/// own); or any other legendary permanent under your control that is a card rather than a token, entering the battlefield from
/// anywhere. Spot, Felis catus prints it.
pub fn this_or_another_nontoken_legendary_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if let Some(fired) = this_enters(q, me.source, event) {
        return Some(fired);
    }
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) => {
            let c = q.chars(*new);
            (!q.obj(*new).token
                && q.controller(*new) == me.controller
                && c.supertypes.legendary
                && crate::targets::is_permanent_card(&c))
            .then(|| Fired::PLAIN)
            .flatten()
        }
        _ => None,
    }
}

pub const THIS_OR_ANOTHER_NONTOKEN_LEGENDARY_PERMANENT_YOU_CONTROL_ENTERS: Trigger =
    when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_legendary_permanent_you_control_enters);
pub const ARTIFACT_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, artifact_you_control_enters);
pub const NONTOKEN_ARTIFACT_YOU_CONTROL_ENTERS: Trigger =
    when_asked(EventMask::ZONE_CHANGE, nontoken_you_control_enters::<ARTIFACT_TYPE>);
pub const ANOTHER_ARTIFACT_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, another_artifact_you_control_enters);
pub const ARTIFACT_ENTERS: Trigger = when(EventMask::ZONE_CHANGE, an_artifact_enters);
pub const LAND_PUT_INTO_A_GRAVEYARD_FROM_THE_BATTLEFIELD: Trigger =
    when(EventMask::ZONE_CHANGE, land_put_into_a_graveyard_from_the_battlefield);
pub const ARTIFACT_PUT_INTO_A_GRAVEYARD_FROM_THE_BATTLEFIELD: Trigger =
    when(EventMask::ZONE_CHANGE, artifact_put_into_a_graveyard_from_the_battlefield);
pub const CREATURE_ENTERS: Trigger = when(EventMask::ZONE_CHANGE, creature_enters);
pub const CREATURE_ENTERS_ABOUT_IT: Trigger = when(EventMask::ZONE_CHANGE, creature_enters_about_it);
pub const ANOTHER_CREATURE_ENTERS: Trigger = when(EventMask::ZONE_CHANGE, another_creature_enters);
pub const ANOTHER_CREATURE_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_enters);
pub const ANOTHER_CREATURE_YOU_CONTROL_LEAVES: Trigger = when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_leaves);
pub const CREATURE_YOU_CONTROL_WITH_FLYING_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, creature_you_control_with_flying_enters);
pub const ANOTHER_CREATURE_YOU_CONTROL_WITH_FLYING_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_with_flying_enters);
pub const THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_WITH_FLYING_ENTERS: Trigger =
    when_asked(EventMask::ZONE_CHANGE, this_or_another_creature_you_control_with_flying_enters);
pub const CREATURE_DIES: Trigger = when(EventMask::ZONE_CHANGE, creature_dies);
/// "Whenever this creature or another creature dies" (CR 700.7): Blood Artist.
pub const THIS_OR_ANOTHER_CREATURE_DIES: Trigger = when(EventMask::ZONE_CHANGE, this_or_another_of_types_dies::<{ types::CREATURE }>);

/// "Whenever an opponent searches their library" (CR 701.23): a search of their own library by a player other than this
/// permanent's controller, whether or not it finds anything. That opponent is the subject ("that player"). Ob Nixilis, Unshackled,
/// Archivist of Oghma and Wan Shi Tong, Librarian print it.
pub fn an_opponent_searches_their_library(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Searched { player, library } if player == library && *player != q.controller(source) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}
/// "Whenever an opponent searches their library" (CR 701.23): see `an_opponent_searches_their_library`.
pub const AN_OPPONENT_SEARCHES_THEIR_LIBRARY: Trigger = when(EventMask::SEARCHED, an_opponent_searches_their_library);

/// A different creature dies, using the characteristics it last had on the battlefield.
pub const ANOTHER_CREATURE_DIES: Trigger = when(EventMask::ZONE_CHANGE, another_creature_dies);
pub const CREATURE_AN_OPPONENT_CONTROLS_DIES: Trigger = when_asked(EventMask::ZONE_CHANGE, creature_an_opponent_controls_dies);
pub const CREATURE_YOU_CONTROL_DIES: Trigger = when_asked(EventMask::ZONE_CHANGE, creature_you_control_dies);
pub const THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_DIES: Trigger = when_asked(EventMask::ZONE_CHANGE, this_or_another_creature_you_control_dies);
pub const ANOTHER_CREATURE_YOU_CONTROL_DIES: Trigger = when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_dies);
pub const THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_WITH_COUNTERS_DIES: Trigger =
    when_asked(EventMask::ZONE_CHANGE, this_or_another_creature_you_control_with_counters_dies);
pub const CREATURE_YOU_CONTROL_LEAVES_WITHOUT_DYING: Trigger = when_asked(EventMask::ZONE_CHANGE, creature_you_control_leaves_without_dying);
pub const THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_LEAVES_WITHOUT_DYING: Trigger =
    when_asked(EventMask::ZONE_CHANGE, this_or_another_creature_you_control_leaves_without_dying);
pub const ANOTHER_CREATURE_YOU_CONTROL_LEAVES_WITHOUT_DYING: Trigger = when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_leaves_without_dying);

/// "Whenever a nontoken creature you control dies" (CR 700.4, 603.10a, 111.7): a creature you controlled as it died, one that was not
/// a token, looked back on as it last was on the battlefield. This permanent too, if it is one. Zahur, Glory's Past prints it.
pub fn nontoken_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).token => None,
        _ => creature_you_control_dies(q, me, event),
    }
}

/// "Whenever [a] nontoken artifact you control [is] put into a graveyard from the battlefield" (CR 603.6c, 603.10a, 111.7): an artifact
/// you controlled as it left, one that was not a token, looked back on as it last was on the battlefield. This permanent too, if it is
/// one. "One or more" adds `.once_per_batch()` (CR 603.2c). Farid, Enterprising
/// Salvager and Ratchet, Rescue Racer print it.
pub fn nontoken_artifact_you_control_put_into_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::A, event, |q, old| !q.obj(old).token && q.chars(old).is(CardType::Artifact))?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}
pub const NONTOKEN_ARTIFACT_YOU_CONTROL_PUT_INTO_GRAVEYARD: Trigger =
    when_asked(EventMask::ZONE_CHANGE, nontoken_artifact_you_control_put_into_graveyard);

/// "Whenever another nontoken creature you control dies" (CR 700.4, 603.10a, 111.7): as above, but never this permanent. Agent Venom
/// prints it.
pub fn another_nontoken_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).token => None,
        _ => another_creature_you_control_dies(q, me, event),
    }
}

/// `another_nontoken_creature_you_control_dies` for an ability about the creature that died (`StackItem::subject`), from which
/// "return it" and "that card" find what it became (CR 400.7). Liesa, Forgotten Archangel and Koll, the Forgemaster print it.
pub fn another_nontoken_creature_you_control_dies_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::Another, event, |q, old| !q.obj(old).token && q.chars(old).is(CardType::Creature))?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}
pub const ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT: Trigger =
    when_asked(EventMask::ZONE_CHANGE, another_nontoken_creature_you_control_dies_about_it);

/// "Whenever [this creature] or another nontoken creature you control dies" (CR 700.4, 603.10a, 201.5, 700.7): "nontoken" qualifies
/// only "another ... creature", so this permanent triggers it whatever it is, a token copy of it or a noncreature included; any other creature you
/// controlled as it died, looked back on as it last was on the battlefield, only if it was not a token (CR 111.7). The ability is
/// about the creature that died, from which "that card" finds what it became (CR 400.7). Avacyn, Angel of Horror and Totentanz,
/// Swarm Piper print it.
pub fn this_or_another_nontoken_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::ThisOrAnother, event, |q, old| !q.obj(old).token && q.chars(old).is(CardType::Creature))?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}
pub const NONTOKEN_CREATURE_YOU_CONTROL_DIES: Trigger = when_asked(EventMask::ZONE_CHANGE, nontoken_creature_you_control_dies);
pub const ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES: Trigger = when_asked(EventMask::ZONE_CHANGE, another_nontoken_creature_you_control_dies);
pub const THIS_OR_ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES: Trigger =
    when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_creature_you_control_dies);
/// "Whenever you cast an enchantment spell" (CR 603.2): the spell is the subject. Verduran Enchantress and Dathon, His Heart Open print it.
pub fn you_cast_an_enchantment(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).is(CardType::Enchantment) => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

pub const ENCHANTMENT_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_an_enchantment);

pub const ARTIFACT_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, artifact_spell_you_cast);

/// "Whenever you cast a planeswalker spell" (CR 603.2, 601.2i, 109.5): a spell its controller casts that is a planeswalker spell
/// as it stands on the stack; a copy is not cast (CR 707.10). In a graveyard "you" is the card's owner (CR 113.8). Jaya's
/// Phoenix and Interplanar Beacon print it.
pub fn you_cast_a_planeswalker_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).is(CardType::Planeswalker) => Fired::PLAIN,
        _ => None,
    }
}
pub const SPIRIT_OR_ARCANE_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, spirit_or_arcane_spell_you_cast);
pub const LEGENDARY_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, legendary_spell_you_cast);
pub const CREATURE_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, creature_spell_you_cast);
pub const DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT: Trigger = when(EventMask::DAMAGE, deals_combat_damage_to_player_event);
pub const DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT: Trigger = DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
pub const DEALS_COMBAT_DAMAGE_TO_PLAYER: Trigger = when(EventMask::DAMAGE, deals_combat_damage_to_player);
/// "Whenever an enchanted creature you control deals combat damage to a player" (see `enchanted_creature_you_control_deals_combat_damage_to_player`).
pub const ENCHANTED_CREATURE_YOU_CONTROL_DEALS_COMBAT_DAMAGE_TO_PLAYER: Trigger =
    when(EventMask::DAMAGE, enchanted_creature_you_control_deals_combat_damage_to_player);

/// "Whenever a creature deals combat damage to you" (CR 510.2, 603.2): one trigger for each creature that deals combat
/// damage above zero to the ability's controller, with that creature as the trigger's subject. Right of Vengeance prints
/// it on a delayed ability that lasts the turn, so "you" is that ability's controller (CR 603.7d).
pub fn creature_deals_combat_damage_to_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && *p == me.controller && q.chars(*from).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*from))
        }
        _ => None,
    }
}

/// "Whenever a creature deals combat damage to you" as a trigger condition: `triggered(CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU, ..)`.
pub const CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU: Trigger = when_asked(EventMask::DAMAGE, creature_deals_combat_damage_to_you);

/// "Whenever a creature deals damage to you" (CR 120.3, 603.2): one trigger for each creature that deals damage to the ability's
/// controller, of any kind (combat or not) and whoever controls it, with that creature as the trigger's subject. "A creature" is a
/// creature permanent, or one as it last existed on the battlefield (CR 109.2, 608.2h), never a creature card discarded for its
/// ability or a spell (`prevention::is_a_creature_as_a_source`). No Mercy and Dread print it.
pub fn creature_deals_damage_to_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), .. }
            if *p == me.controller && crate::prevention::is_a_creature_as_a_source(q, *from) =>
        {
            Fired::about(Target::Object(*from))
        }
        _ => None,
    }
}

/// "Whenever a creature deals damage to you" as a trigger condition: see `creature_deals_damage_to_you`.
pub const CREATURE_DEALS_DAMAGE_TO_YOU: Trigger = when_asked(EventMask::DAMAGE, creature_deals_damage_to_you);

pub const OPPONENT_ACTIVATES_ABILITY_OF_ARTIFACT_CREATURE_OR_LAND: Trigger =
    when_asked(EventMask::ABILITY_ACTIVATED, opponent_activates_ability_of_artifact_creature_or_land);
pub const YOU_ACTIVATE_A_LOYALTY_ABILITY: Trigger = when_asked(EventMask::ABILITY_ACTIVATED, you_activate_a_loyalty_ability);
pub const YOU_ACTIVATE_AN_EXHAUST_ABILITY: Trigger = when_asked(EventMask::ABILITY_ACTIVATED, you_activate_an_exhaust_ability);

/// "Whenever this creature transforms into [this face]" (CR 701.27f): the ability is that face's, so it is there to see
/// only once the permanent has turned over to it (CR 603.2, 603.6). A permanent that enters with this face up has not
/// transformed (CR 712.11). It triggers if the permanent converts too (CR 701.27f). Ashling, Rimebound, Revealing Eye and Sygg,
/// Wanderbrine Shield print it.
pub fn this_transforms(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Transformed { object } | Event::Converted { object } if *object == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this creature enters or transforms into [this face]": either event (CR 603.2). Ashling, Rekindled and Sygg,
/// Wanderwine Wisdom print it.
pub fn this_enters_or_transforms(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_enters(q, source, event).or_else(|| this_transforms(q, source, event))
}

/// "When this permanent enters or leaves the battlefield" (CR 113.2c, 603.2, 603.6a, 603.6c): one triggered ability with two
/// conditions, its own entering the battlefield or its own leaving it, which looks back for the leaving alone (CR 603.10a;
/// `CardTable::looks_back` decides it per event). Cryogen Relic, Sewer-veillance Cam and Experimental Synthesizer print it. The
/// `listens` mask is `ZONE_CHANGE`.
pub fn this_enters_or_leaves(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_enters(q, source, event).or_else(|| this_leaves(q, source, event))
}

pub const THIS_ENTERS_OR_LEAVES: Trigger = when(EventMask::ZONE_CHANGE, this_enters_or_leaves);
pub const THIS_TRANSFORMS: Trigger = when(EventMask::TRANSFORMED, this_transforms);
pub const THIS_ENTERS_OR_TRANSFORMS: Trigger = when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::TRANSFORMED.0), this_enters_or_transforms);

/// "When this creature is turned face up" (CR 708.8, 702.168d, 701.58b, 603.2): the face-down permanent that is turned up is this one, whoever turns
/// it. Its face-up abilities exist from the moment it is turned up (CR 708.8), so the ability triggers on that event. A creature that
/// enters face up has not been turned up. `data[0]` is the X chosen for the cost paid to turn it up (CR 107.3d, 702.37f, 702.168e), 0
/// if an effect turned it up, which `.counted_by_amount()` makes the ability's X (`StackItem::counted`): Bane of the Living and
/// Warbreak Trumpeter. Aurelia's Vindicator, Essence of Antiquity and Forum Familiar print it.
fn this_turned_face_up(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::TurnedFaceUp { permanent, x, .. } if *permanent == source => Some(Fired { subject: Target::None, data: [*x, 0] }),
        _ => None,
    }
}
pub const THIS_TURNED_FACE_UP: Trigger = when(EventMask::TURNED_FACE_UP, this_turned_face_up);

/// "Whenever this creature phases in" (CR 702.26c, 603.2): this permanent phased in, in its controller's untap step or as an effect
/// ends, however it had phased out; the trigger waits for the upkeep when it was the untap step (CR 502.4). Shimmering Efreet, Teferi's
/// Imp and Warping Wurm print it.
fn this_phases_in(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::PhasedIn { permanent, .. } if *permanent == source => Fired::PLAIN,
        _ => None,
    }
}
pub const THIS_PHASES_IN: Trigger = when(EventMask::PHASED_IN, this_phases_in);

/// "Whenever this creature phases out" (CR 702.26b, 603.10b), looking back at the permanent as it was before, whether it phased out
/// directly or with what it is attached to (CR 702.26g). It has not left the battlefield (CR 702.26d). Teferi's Imp prints it.
fn this_phases_out(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::PhasedOut { permanent, .. } if *permanent == source => Fired::PLAIN,
        _ => None,
    }
}
pub const THIS_PHASES_OUT: Trigger = when(EventMask::PHASED_OUT, this_phases_out);

/// "When this creature phases out or leaves the battlefield": one ability for either event (CR 603.2). Ertai's Familiar prints it.
fn this_phases_out_or_leaves(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_phases_out(q, source, event).or_else(|| this_leaves(q, source, event))
}
pub const THIS_PHASES_OUT_OR_LEAVES_THE_BATTLEFIELD: Trigger =
    when(EventMask(EventMask::PHASED_OUT.0 | EventMask::ZONE_CHANGE.0), this_phases_out_or_leaves);

/// "When this creature enters or is turned face up" (CR 603.6a, 116.2b, 708.8): one ability with two events, the source's own zone
/// change onto the battlefield or its own turning face up, so a creature that enters face up and is never turned up triggers once,
/// and one cast face down triggers when it is turned up, not when it enters (it has no abilities then, CR 708.2). Culvert Ambusher
/// and Offender at Large print it. The `listens` mask is `ZONE_CHANGE | TURNED_FACE_UP`.
fn this_enters_or_turned_face_up(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_turned_face_up(q, source, event).or_else(|| this_enters(q, source, event))
}
pub const THIS_ENTERS_OR_TURNED_FACE_UP: Trigger =
    when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::TURNED_FACE_UP.0), this_enters_or_turned_face_up);

/// "Whenever this creature deals combat damage to a player or planeswalker": one triggering for each player or
/// planeswalker it dealt damage to (CR 603.2c), judged as the damage is dealt (CR 510.2). Psychic Frog prints it, and Sygg,
/// Wanderwine Wisdom grants it.
pub fn deals_combat_damage_to_player_or_planeswalker(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target, amount, kind, .. } if kind.is_combat() && *dealer == source && *amount > 0 => match target {
            Target::Player(_) => Fired::PLAIN,
            Target::Object(id) if q.chars(*id).is(CardType::Planeswalker) => Fired::PLAIN,
            _ => None,
        },
        _ => None,
    }
}

pub const DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER: Trigger =
    when(EventMask::DAMAGE, deals_combat_damage_to_player_or_planeswalker);

/// "Whenever this creature deals combat damage to a player or battle" (CR 510.2, 603.2c): one triggering for each player or
/// battle it dealt damage to, the one damaged as the trigger's subject with the amount it was dealt in bounded `data[0]`, so
/// `.damage_amount()` gives "that many" for that one alone. Doomskar Warrior and Archpriest of Shadows print it. A creature
/// dealing damage to a battle removes defense counters from it (CR 310.6), so it counts like a player; the planeswalker
/// trigger above does not match battles.
pub fn deals_combat_damage_to_player_or_battle_event(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target, amount, kind, .. } if kind.is_combat() && *dealer == source && *amount > 0 => match target {
            Target::Player(_) => Some(Fired { subject: *target, data: [*amount, 0] }),
            Target::Object(id) if q.chars(*id).is(CardType::Battle) => Some(Fired { subject: *target, data: [*amount, 0] }),
            _ => None,
        },
        _ => None,
    }
}

pub const DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT: Trigger = when(EventMask::DAMAGE, deals_combat_damage_to_player_or_battle_event);

/// "When enchanted creature dies" (CR 603.6c, 603.10a): inspect the attachment and creature on the board before
/// the zone change. Return both the last battlefield object and the new graveyard object: Creature Bond needs the
/// former's last characteristics and controller; Ferocity of the Hunt returns the latter.
pub fn enchanted_creature_died(q: &dyn Query, source: ObjectId, event: &Event) -> Option<(ObjectId, ObjectId)> {
    match event {
        Event::ZoneChange { old, new, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard)
                && q.obj(source).attached_to == Some(*old) && q.chars(*old).is(CardType::Creature) => Some((*old, *new)),

        _ => None,
    }
}

/// "When enchanted creature is dealt damage" (CR 603.2c): the creature this Aura enchants as the damage is dealt, the
/// subject, `.damage_amount()` for "that much"; what several sources deal it at once is one trigger for the total
/// (`when_dealt_damage`). Pain for All, Cracked Skull, Sleep Magic, Sporogenic Infection and Cryoshatter (with
/// `Trigger::or_when`) print it.
pub const ENCHANTED_CREATURE_DEALT_DAMAGE: Trigger = when_dealt_damage(to_the_enchanted_creature);

fn to_the_enchanted_creature(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(hurt) if q.attached_to(me.source) == Some(hurt))
}



/// Whenever a permanent of card type TYPE you control is put into a graveyard from the battlefield
/// (CR 603.10a): use its last battlefield characteristics and controller. Tablet of Epityr and
/// Titania, Protector of Argoth print this for artifacts and lands respectively.
pub fn type_you_control_to_graveyard<const TYPE: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && to.is(ZoneKind::Graveyard)
                && q.chars(*old).types.0 & (1 << TYPE) != 0
                && q.controller(*old) == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever this creature attacks and isn't blocked" (CR 509.1h, 603.2): the creature itself was declared as an attacker and
/// no creature blocked it. The ability is about the attacker. Merchant Ship and Murk Dwellers print it.
pub fn this_attacks_and_isnt_blocked(_: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Unblocked { attacker, .. } if *attacker == asker.source => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "Whenever a [subtype] deals combat damage to a player" (CR 510.2, 603.2), for an ability about "its controller": one trigger
/// for each permanent of the subtype `SUBTYPE` (`lands::sub`), whoever controls it, that dealt it, the type read through the words
/// of the source's text (CR 612.2). The subject is that permanent, whose controller is read as the ability resolves, or as it
/// last existed (CR 608.2h: `Game::controller`). Damage of 0 is not dealt (CR 120.8) and is no event. Synapse Sliver and Brood Sliver print it.
pub fn a_subtype_deals_combat_damage_to_a_player<const SUBTYPE: u16>(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::Damage { source: from, target: Target::Player(_), kind, .. }
            if kind.is_combat() && q.chars(from).has_subtype(crate::lands::word(q, source, SUBTYPE)) =>
        {
            Fired::about(Target::Object(from))
        }
        _ => None,
    }
}

/// "Whenever another permanent you control with mana value `minimum` or greater enters" (CR 603.6a, 202.3): the permanent as
/// it enters the battlefield, other than the ability's own source, under its controller's control as it enters, with a mana
/// value (CR 202.3, `Query::mana_value`: a token's or a copy's as the rules read it) of at least `minimum`. Each card adds
/// what makes its own permanent count: Simulacrum Synthesizer an artifact, Jean-Luc Picard, Luminary a historic permanent.
pub fn another_permanent_you_control_enters_with_mana_value_at_least(
    q: &dyn Query,
    me: &Asker,
    event: &Event,
    minimum: u32,
) -> Option<ObjectId> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source && to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.mana_value(*new) >= minimum =>
        {
            Some(*new)
        }
        _ => None,
    }
}

/// Whether characteristics are historic (CR 700.6): an artifact, a legendary permanent, or a Saga. `is_historic` asks it of
/// a permanent through the layers; On the Shoulders of Giants of the characteristics the layers before its own left, so a
/// permanent an earlier layer made an artifact is historic to what it grants.
pub fn is_historic_chars(c: &Chars) -> bool {
    c.is(CardType::Artifact) || c.supertypes.legendary || c.has_subtype(Subtype::Saga)
}

/// Whether a permanent is historic (CR 700.6): an artifact, a legendary permanent, or a Saga. Jean-Luc Picard, Luminary asks
/// it of the permanent entering; Jhoira, Weatherlight Corsair of a permanent card (adding that it must be one).
pub fn is_historic(q: &dyn Query, id: ObjectId) -> bool {
    is_historic_chars(&q.chars(id))
}

/// `you_cast_a_historic_spell` with the spell as the subject ("that spell's mana value", CR 608.2k). Jamie McCrimmon and Sarah Jane
/// Smith use it.
pub const HISTORIC_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, |q, me, event| match event {
    Event::SpellCast { spell, .. } => you_cast_a_historic_spell(q, me, event).and(Fired::about(Target::Object(*spell))),
    _ => None,
});

/// "Whenever you cast an Adventure spell" (CR 603.2, 716.3): the spell is the subject. Only the Adventure half is an Adventure spell
/// (CR 716.3b); the creature or other permanent half of the same card, cast from exile later, is not. Chancellor of Tales and Storyteller Pixie print it.
pub fn you_cast_an_adventure_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).has_subtype(Subtype::Adventure) => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

pub const ADVENTURE_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_an_adventure_spell);

/// "Whenever the final chapter ability of a Saga you control resolves" (CR 603.2, 608.2n, 715.2d-e): that Saga is the subject
/// ("that Saga's mana value"). "The final chapter ability of a Saga is the ability with the greatest chapter number among
/// chapter abilities that Saga has" (the rulings of both cards), judged once the ability has left the stack of the Saga as it
/// is then, or as it last was on the battlefield if it has left (CR 603.10, 608.2h): whether it is a Saga, who controls it -
/// not who controls the ability - and the chapter abilities it has. One it no longer has is not among them, and of "III, IV"
/// (two abilities, CR 715.2c) only IV is the final one. Each resolution is one event, a copy's and an additional triggering's
/// alike; a chapter ability that is countered or has no legal target does not resolve (CR 608.2b). Tom Bombadil and Narci, Fable
/// Singer print it.
///
/// A Saga that is phased out then is treated as though it doesn't exist (CR 702.26b): it is not a Saga you control, whatever it last
/// was phased in, and its ability's resolution triggers nothing.
///
/// One of these is a reading the owner is asked about, not a settled rule: that a Saga which became a copy of another Saga with the
/// same final chapter number no longer has the ability that resolved, so it triggers nothing.
pub fn final_chapter_ability_of_a_saga_you_control_resolves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Resolved { source: saga, ability, .. } = *event else { return None };
    if is_final_chapter_ability_of_a_saga_you_control(q, me, saga, ability) { Fired::about(Target::Object(saga)) } else { None }
}

/// Whether `ability` is the final chapter ability (CR 715.2e) of `saga`, a Saga you control: a chapter ability it
/// has, with the greatest chapter number among those it has. Shared by "whenever the final chapter ability of a Saga you control
/// resolves" (Tom Bombadil) and "triggers" (Historian's Boon).
pub fn is_final_chapter_ability_of_a_saga_you_control(q: &dyn Query, me: &Asker, saga: ObjectId, ability: AbilityRef) -> bool {
    let Some(chapter) = q.triggered_ability(ability).map(|a| a.chapter) else { return false };
    // `Query::controller` and `Query::chars` would answer of a phased-out Saga as it last was phased in.
    if chapter == 0 || q.obj(saga).zone.is(ZoneKind::PhasedOut) || q.controller(saga) != me.controller {
        return false;
    }
    let chars = q.chars(saga);
    chars.has_subtype(Subtype::Saga)
        && chars.abilities().any(|a| a == ability)
        && chapter == final_chapter(chars.abilities().map(|a| q.card_table().ability(a)))
}

pub const FINAL_CHAPTER_ABILITY_OF_YOUR_SAGA_RESOLVES: Trigger =
    when_asked(EventMask::RESOLVED, final_chapter_ability_of_a_saga_you_control_resolves);

/// "Whenever a permanent you control becomes the target of a spell or ability an opponent controls" (CR 115.1, 603.2): any permanent
/// on the battlefield, not only a creature (the creature-only trigger is `YOUR_CREATURE_TARGETED_BY_AN_OPPONENT`), which is the
/// trigger's subject. Battle Mammoth and Mila, Crafty Companion print it.
pub fn permanent_you_control_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, .. }
            if q.state().opponents(me.controller).any(|p| p == *controller)
                && q.is_on_battlefield(*t)
                && q.controller(*t) == me.controller =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

/// "Whenever a token you control leaves the battlefield" (CR 603.6c, 603.10a, 111.7): any token, creature or not, leaving for
/// any zone, looked back on as it last was on the battlefield, under the controller it last had - one trigger for each token,
/// this permanent leaving beside them still seeing them. A token phasing out does not leave (CR 702.26d). Boomer Scrapper and
/// Nadier's Nightblade print it. The `listens` mask is `ZONE_CHANGE`.
pub fn token_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. } if from.is(ZoneKind::Battlefield) && q.obj(*old).token && q.obj(*old).controller == me.controller => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// The opponent of `you` that `dealt` is damage to, dealt by a Pirate `you` controlled as it dealt it (CR 120.3, 109.2): damage,
/// combat or not, from a permanent - a spell or a card in another zone is no "Pirate you control" - and to a player, not a
/// permanent. A Pirate that has phased out since, asked again as the ability resolves, still dealt it (CR 702.26d). The word
/// Pirate is read through `source`'s text (CR 612.2).
fn opponent_a_pirate_of_yours_damaged(q: &dyn Query, source: ObjectId, you: PlayerId, dealt: &cantrip_api::history::DamageDealt) -> Option<PlayerId> {
    match dealt.target {
        Target::Player(p)
            if dealt.amount > 0
                && p != you
                && dealt.controller == you
                && crate::prevention::is_a_permanent_as_a_source(q, dealt.source)
                && dealt.chars(q).has_subtype(q.words(source).subtype(Subtype::Pirate)) =>
        {
            Some(p)
        }
        _ => None,
    }
}

/// "Whenever one or more Pirates you control deal damage to your opponents" (CR 603.2c), for a `.sums_per_subject()` trigger:
/// the game records each Pirate's damage to each player as an event of its own, so all dealt at once make one trigger, counting
/// them in `data[0]`, with `data[1]` the place in the history where they begin (the events are recorded after the triggers are
/// found). `opponents_your_pirates_damaged` reads it back. Malcolm, Keen-Eyed Navigator and Breeches, Brazen Plunderer print it.
pub fn pirates_you_control_deal_damage_to_opponents(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    opponent_a_pirate_of_yours_damaged(q, me.source, me.controller, &cantrip_api::history::DamageDealt::of(event)?)?;
    Some(Fired { subject: Target::None, data: [1, q.history().head()] })
}

/// "Each opponent dealt damage" or "those opponents" of `pirates_you_control_deal_damage_to_opponents` (CR 603.2c, 608.2h): each
/// once, however many of the Pirates hit that player, and only by the damage that triggered this, not what has been dealt since.
pub fn opponents_your_pirates_damaged(q: &dyn Query, item: &StackItem) -> Vec<PlayerId> {
    let [hits, first] = item.data;
    let mut damaged: Vec<PlayerId> = Vec::new();
    let dealt = q.history().all().iter().skip(first as usize).filter_map(|r| cantrip_api::history::DamageDealt::of(&r.event));
    for p in dealt.filter_map(|d| opponent_a_pirate_of_yours_damaged(q, item.object, item.controller, &d)).take(hits as usize) {
        if !damaged.contains(&p) {
            damaged.push(p);
        }
    }
    damaged
}

/// "No opponent has more life than that player" (the ruling of 2022-06-10): none of `you`'s opponents still in the game has more
/// life than the player attacked; `you` and their own life are not compared. Guild Artisan, Sword Coast Sailor and Agent of the
/// Shadow Thieves ask it again as their abilities resolve (CR 603.4).
pub fn no_opponent_has_more_life(q: &dyn Query, you: PlayerId, attacked: PlayerId) -> bool {
    let state = q.state();
    let life = state.player(attacked).life;
    state.opponents(you).all(|other| state.player(other).life <= life)
}

/// "Whenever this creature attacks a player, if no opponent has more life than that player" (CR 508.3a, 603.4): a player, not a
/// planeswalker or battle; the "if" is asked here, since a condition doesn't know the player, and the player is the subject. The
/// three commander Backgrounds Guild Artisan, Sword Coast Sailor and Agent of the Shadow Thieves give it.
pub fn this_attacks_a_player_no_opponent_outlives(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_attacks_defender(q, me.source, event)
        .filter(|fired| matches!(fired.subject, Target::Player(player) if no_opponent_has_more_life(q, me.controller, player)))
}
