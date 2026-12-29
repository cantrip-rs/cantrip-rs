//! "The Ring tempts you" (CR 701.54), the keyword action of The Lord of the Rings: Tales of Middle-earth: Call of the Ring,
//! Bilbo, Retired Burglar, Claim the Precious, Frodo Baggins and the rest of the 54 printed cards that say it.
//!
//! - **The keyword action** is `the_ring_tempts_you` (an effect, "you" being the ability's controller) and `tempts` (any
//!   player, any source). The player gets their Ring first if they have none (CR 701.54c), then chooses a creature they
//!   control - they must if they control one, and it may be the one that is their Ring-bearer already (CR 701.54a) - and the
//!   core makes it their Ring-bearer and records that the Ring tempted them, even with nothing to choose (CR 701.54d;
//!   `Game::the_ring_tempts`).
//! - **The Ring-bearer** is a designation, the core's `Marks::ring_bearer` (CR 701.54b): no ability and no copiable value,
//!   so a copy of a Ring-bearer is not one and a Ring-bearer that becomes a copy of something stays one. It ends as another
//!   creature becomes that player's Ring-bearer, as another player gains control of it, or as it leaves the battlefield.
//!   "Is your Ring-bearer" (CR 701.54e) is `Query::ring_bearer` / `Query::is_ring_bearer`.
//! - **The Ring** is an emblem (CR 114), `THE_RING`, one for each player, made by the first temptation. Its four abilities
//!   are its own, each there once the Ring has tempted its owner that many times (CR 701.54c). That number is the event
//!   history's: how many `Event::RingTempted` it holds for the player (`History::times_ring_tempted`, which the cards that
//!   ask it read too), so nothing counts them as they happen. The Ring has tempted a player at least once wherever their
//!   Ring exists, so its first ability needs no condition; each of the others asks the count as its event happens - a
//!   triggered ability triggers only if its source has it then (CR 603.2), and the count never goes down.
//! - **The events**: "whenever the Ring tempts you" is `RING_TEMPTS_YOU`, about the creature chosen, if any, and with "if you
//!   chose a creature other than [this] as your Ring-bearer" `RING_TEMPTS_YOU_CHOOSING_ANOTHER`; "whenever you choose a
//!   creature as your Ring-bearer" is `YOU_CHOOSE_A_RING_BEARER`, about that creature.
//!
//! `THE_RING` is in every card table the cards crate makes (`cantrip_cards::all` registers it once), so no card that tempts
//! lists it.

use crate::{choose, delayed, select};
use cantrip_api::*;

/// The Ring tempts `player` (CR 701.54a, 701.54c-d), as `source` (the spell or ability saying so) resolves: they get the Ring
/// if they have none, then choose a creature they control as their Ring-bearer - asked even when there is one, and nothing
/// asked when there is none - and the Ring has tempted them.
pub fn tempts(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<(), Suspend> {
    // "If a player doesn't have an emblem named The Ring at the time the Ring tempts them, they get an emblem named The Ring
    // before choosing a creature to be their Ring-bearer" (CR 701.54c).
    let ring = g.card_id(&THE_RING);
    if !g.state().zone(Zone::COMMAND).iter().any(|&id| g.obj(id).card == ring && g.obj(id).owner == player) {
        g.create_emblem(ring, player);
    }
    // "Choose a creature you control" (CR 701.54a): not a target, so hexproof and protection don't matter.
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::select(g, player, source, Purpose::Choose, creatures, select::creature_permanents(select::exactly(1)))?;
    g.the_ring_tempts(player, chosen.first().copied());
    Ok(())
}

/// "The Ring tempts you" (CR 701.54a) as a spell's or ability's effect: `tempts` its controller.
pub fn the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tempts(g, item.controller, item.object)
}

/// "Whenever the Ring tempts you" (CR 701.54d): the ability's controller was tempted, about the creature they chose as their
/// Ring-bearer (`Target::None` when they controlled none). Ringwraiths and Sméagol, Helpful Guide print it.
pub const RING_TEMPTS_YOU: Trigger = when_asked(EventMask::RING_TEMPTED, ring_tempts_you);

fn ring_tempts_you(_: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::RingTempted { player, bearer } if player == asker.controller => Fired::about(bearer.map_or(Target::None, Target::Object)),
        _ => None,
    }
}

/// "Whenever the Ring tempts you, if you chose a creature other than [this] as your Ring-bearer" (CR 701.54a, 701.54d, 603.4): about
/// that creature. A temptation with no creature to choose chose none, so it is no such one. What was chosen is a past fact, which
/// cannot have changed by the time the ability resolves, so the "if" is asked here once. Aragorn, Company Leader, Faramir, Field
/// Commander, Galadriel of Lothlórien and Gandalf, Friend of the Shire print it.
pub const RING_TEMPTS_YOU_CHOOSING_ANOTHER: Trigger = when_asked(EventMask::RING_TEMPTED, ring_tempts_you_choosing_another);

fn ring_tempts_you_choosing_another(_: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::RingTempted { player, bearer: Some(bearer) } if player == asker.controller && bearer != asker.source => {
            Fired::about(Target::Object(bearer))
        }
        _ => None,
    }
}

/// "Whenever you choose a creature as your Ring-bearer" (CR 701.54a): about that creature, whether or not it was the
/// Ring-bearer already. Call of the Ring prints it.
pub const YOU_CHOOSE_A_RING_BEARER: Trigger = when_asked(EventMask::RING_BEARER_CHOSEN, you_choose_a_ring_bearer);

fn you_choose_a_ring_bearer(_: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::RingBearerChosen { player, creature } if player == asker.controller => Fired::about(Target::Object(creature)),
        _ => None,
    }
}

// --- The Ring --------------------------------------------------------------------------------------------------------

/// Whether `creature` is the Ring's owner's Ring-bearer (CR 701.54e), asked as the Ring's abilities are: "your Ring-bearer".
fn yours(q: &dyn Query, ring_controller: PlayerId, creature: ObjectId) -> bool {
    q.is_ring_bearer(creature) && q.controller(creature) == ring_controller
}

/// "Your Ring-bearer" for the Ring's static ability (CR 701.54e, 613.1d): the permanent with the designation under the
/// Ring's controller's control, as layer 2 left control.
fn your_ring_bearer(q: &dyn LayerQuery, ring: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let o = q.state().obj(affected);
    o.marks.ring_bearer && o.zone.is(ZoneKind::Battlefield) && o.became.is_none() && q.controller(affected) == q.controller(ring)
}

/// "... is legendary" (CR 205.4a, layer 4): the supertype added to what it is.
fn legendary(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.supertypes.legendary = true;
}

/// "... and can't be blocked by creatures with greater power" (CR 509.1b): of the Ring `ring`, whether `blocker` may block
/// `attacker` - not when the attacker is its owner's Ring-bearer and the blocker's power is greater than the attacker's, both
/// as they are as blockers are declared.
fn not_by_greater_power(q: &dyn Query, ring: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    if !yours(q, q.controller(ring), attacker) {
        return true;
    }
    match (q.chars(blocker).power, q.chars(attacker).power) {
        (Some(b), Some(a)) => b <= a,
        _ => true,
    }
}

/// "As long as the Ring has tempted that player N or more times, it has [ability]" (CR 701.54c), for the Ring's triggered
/// abilities: whether its owner has been tempted that often when the event happens. Frodo, Adventurous Hobbit asks it of his
/// controller ("the Ring has tempted you two or more times this game").
pub fn tempted_at_least(q: &dyn Query, player: PlayerId, times: usize) -> bool {
    q.history().times_ring_tempted(player) >= times
}

/// "Whenever your Ring-bearer attacks" (CR 508.3a), once the Ring has tempted its owner twice.
fn your_ring_bearer_attacks(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Attacks { attacker, .. } if yours(q, asker.controller, attacker) && tempted_at_least(q, asker.controller, 2) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever your Ring-bearer becomes blocked by a creature" (CR 509.3d: once for each creature blocking it), once the Ring
/// has tempted its owner three times: about the blocking creature.
fn your_ring_bearer_becomes_blocked_by_a_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event.becomes_blocked_by() {
        Some((blocker, attacker))
            if yours(q, asker.controller, attacker) && q.chars(blocker).is(CardType::Creature) && tempted_at_least(q, asker.controller, 3) =>
        {
            Fired::about(Target::Object(blocker))
        }
        _ => None,
    }
}

/// "Whenever your Ring-bearer deals combat damage to a player" (CR 510.2, 120.2), once the Ring has tempted its owner four times.
fn your_ring_bearer_deals_combat_damage_to_a_player(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Damage { source, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && amount > 0 && yours(q, asker.controller, source) && tempted_at_least(q, asker.controller, 4) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "... the blocking creature's controller sacrifices it at end of combat": the delayed ability (the Ring's delayed ability 0)
/// set up about the blocking creature.
fn sacrifice_blocker_at_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_end_of_combat(g, item, 0, item.subject);
    Ok(())
}

/// "The blocking creature's controller sacrifices it" (CR 701.21a, 603.7c): the creature, if it is still the object it was
/// on the battlefield (CR 400.7), sacrificed by whoever controls it as the delayed ability resolves - only a permanent's
/// controller can sacrifice it, whoever controlled the Ring's ability.
fn blocking_creatures_controller_sacrifices_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject
        && is_live(g, it)
        && g.is_on_battlefield(it)
    {
        let controller = g.controller(it);
        g.sacrifice(controller, &[it]);
    }
    Ok(())
}

/// "Each opponent loses 3 life" (CR 119.3), together.
fn each_opponent_loses_three_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 3);
    Ok(())
}

const LEGENDARY_AND_EVASIVE: &str = "Your Ring-bearer is legendary and can't be blocked by creatures with greater power.";
const LOOTS: &str = "Whenever your Ring-bearer attacks, draw a card, then discard a card.";
const SACRIFICES_BLOCKER: &str =
    "Whenever your Ring-bearer becomes blocked by a creature, the blocking creature's controller sacrifices it at end of combat.";
const DRAINS: &str = "Whenever your Ring-bearer deals combat damage to a player, each opponent loses 3 life.";

/// The Ring (CR 701.54c): the emblem a player gets the first time the Ring tempts them. Its text's lines are its abilities in
/// the order it gains them, one more each time the Ring tempts its owner, up to four.
pub static THE_RING: CardDef = CardDef {
    name: "The Ring",
    has_cost: false,
    text: "Your Ring-bearer is legendary and can't be blocked by creatures with greater power.\nWhenever your Ring-bearer attacks, draw a card, then discard a card.\nWhenever your Ring-bearer becomes blocked by a creature, the blocking creature's controller sacrifices it at end of combat.\nWhenever your Ring-bearer deals combat damage to a player, each opponent loses 3 life.",
    statics: &[static_ability(Layer::Type, your_ring_bearer, legendary, LEGENDARY_AND_EVASIVE)],
    block_rules: &[not_by_greater_power],
    abilities: &[
        triggered(when_asked(EventMask::ATTACKS, your_ring_bearer_attacks), crate::effects::loot, LOOTS),
        triggered(when_asked(EventMask::BLOCKS, your_ring_bearer_becomes_blocked_by_a_creature), sacrifice_blocker_at_end_of_combat, SACRIFICES_BLOCKER),
        triggered(when_asked(EventMask::DAMAGE, your_ring_bearer_deals_combat_damage_to_a_player), each_opponent_loses_three_life, DRAINS),
    ],
    delayed: &[delayed_trigger(blocking_creatures_controller_sacrifices_it, "The blocking creature's controller sacrifices it at end of combat.")],
    ..CardDef::BLANK
};
