//! Putting counters on a creature its controller chooses as an effect resolves, and counting those on a permanent.

use crate::{choose, select};
use cantrip_api::*;

/// "Put a [kind] counter on each of [up to] N target creatures" (CR 122.1, 601.2c, 608.2b), `KIND` being `CounterKind::X as usize`: one on
/// each target still legal as the ability resolves, put on together, so a "one or more" ability triggers once. Vitality Hunter (a
/// lifelink counter) and Rot-Curse Rakshasa (a decayed counter) print it; `effects::plus_one_counter_on_each_target` is it for
/// +1/+1 counters.
pub fn one_on_each_target<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let puts: Vec<(ObjectId, CounterKind, i32)> =
        crate::targets::legal_objects(g, item).into_iter().map(|creature| (creature, CounterKind::ALL[KIND], 1)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

/// "Put a number of +1/+1 counters equal to [this creature]'s power on target creature" (CR 122.1, 608.2h): the power of the
/// ability's source as it resolves, or as it last was on the battlefield if it has left; none for a power of 0 or less, and nothing
/// without a target that is still legal (CR 608.2b). Maester Seymour and the ability Galuf's Final Act grants print it.
pub fn its_power_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let power = crate::targets::power_or_last_known(g, item.object);
    g.add_counters(target, CounterKind::PlusOne, power);
    Ok(())
}

/// "Where X is the number of [kind] counters on this permanent" (CR 107.3i, 122.1), `KIND` being `CounterKind::X as usize`: read for
/// `counted_by`, the number of targets an activated ability may have, and for what it divides (CR 601.2c-d), as the ability is
/// announced, before a cost that sacrifices the permanent is paid. Vile Requiem, Recantation and Serra's Hymn print it, and
/// Quarantine Field's enters trigger and Midnight Oil's maximum hand size count the same way.
pub fn on_this<const KIND: usize>(q: &dyn Query, asker: &Asker) -> u32 {
    q.obj(asker.source).counters(CounterKind::ALL[KIND]).max(0) as u32
}

/// "Remove all [kind] counters from this [permanent]" as a cost (CR 118.3, 122.1), `KIND` being `CounterKind::X as usize`: every one there is,
/// with no number to announce; with none on it the cost removes none, and is paid. `words` says it with the kind. How many were removed is
/// `on_this` as the ability's `counted_by`. Essence Bottle (elixir) and Sage of Hours (+1/+1) print it.
pub const fn remove_all_from_this<const KIND: usize>(words: fn(&dyn Query, &pay::Payment) -> String) -> pay::PayRule {
    pay::PayRule {
        does: pay::Does::new(pay::Act::RemoveCounters, pay::Zones::NONE, pay::Zones::NONE).to(pay::What::Source),
        takes: |q, p| pay::Take::given(Some(p.asker.source).filter(|&permanent| is_live(q, permanent))),
        pay: |g, _, given| {
            for &permanent in given {
                let all = g.obj(permanent).counters(CounterKind::ALL[KIND]);
                g.remove_counters(permanent, CounterKind::ALL[KIND], all);
            }
            Ok(Some(given.to_vec()))
        },
        words,
        ..pay::PayRule::NOTHING
    }
}

/// "Unless that player puts a counter on a creature they control" (Thelon's Chant and Tourach's Chant, CR 118.12a).
/// The caller supplies the printed population; this recipe asks whether to pay and which one receives the counters.
/// Unlike an effect, a cost cannot choose an object forbidden from receiving its counters (CR 118.3). The original
/// ability remains the question's source, the selected object is its recipient, and `payer` puts the counters as a cost.
/// A replacement reducing the placement to zero still pays (CR 118.11). This does not perform the blight keyword action.
pub fn may_pay_on_one(
    g: &mut dyn Game, payer: PlayerId, source: ObjectId, kind: CounterKind, n: i32,
    candidates: Vec<ObjectId>, question: &'static Question,
) -> Result<Option<ObjectId>, Suspend> {
    if n < 0 || g.state().player(payer).lost { return Ok(None) }
    let eligible: Vec<_> = candidates.into_iter().filter(|&id| {
        let object = g.state().obj(id);
        object.became.is_none() && !object.zone.is(ZoneKind::PhasedOut)
            && (n == 0 || !object.zone.is(ZoneKind::Battlefield) || !g.counters_banned(id, g.controller(id), kind))
    }).collect();
    if eligible.is_empty() || !crate::effects::ask_may(g, payer, source, Purpose::Ask(question))? {
        return Ok(None);
    }
    let purpose = Purpose::PutCounters(kind, u8::try_from(n).unwrap_or(u8::MAX));
    let chosen = choose::cards_from_kind(g, payer, source, purpose, "permanent", eligible.clone(), eligible, 1, false)?;
    let Some(&object) = chosen.first() else { return Ok(None) };
    Ok(g.pay_counter_cost(payer, &[(object, kind, n)]).then_some(object))
}

/// "Put `n` `kind` counters on a creature you control" (CR 122.1, 608.2d): the creature is chosen by the ability's controller as
/// it resolves, not targeted, from the creatures they control then. A lone creature is taken without a question, and with none
/// the instruction does nothing. A creature that cannot have counters is still a legal choice; the counters just aren't put
/// (CR 609.3). Titan of Industry (a shield counter) and Humiliate (a +1/+1 counter) print it.
pub fn put_on_creature_you_control(g: &mut dyn Game, item: &StackItem, kind: CounterKind, n: i32) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = match creatures.as_slice() {
        [] => None,
        [only] => Some(*only),
        _ => {
            let purpose = Purpose::PutCounters(kind, u8::try_from(n).unwrap_or(u8::MAX));
            let rule = select::creature_permanents(select::exactly(1));
            choose::select(g, item.controller, item.object, purpose, creatures, rule)?.first().copied()
        }
    };
    if let Some(creature) = chosen {
        g.add_counters(creature, kind, n);
    }
    Ok(())
}

/// "Distribute `n` `kind` counters among any number of `among`" (CR 122.1, 608.2d): as the effect resolves, its controller decides
/// where each of the `n` counters goes, one at a time, among the creatures listed, not targeting them. A creature may get several and
/// the rest none; all `n` go on (a lone creature is taken without a question), and with none listed nothing is distributed. They are put
/// on together (CR 101.4: one event, so a "one or more counters" ability triggers once). It is not 601.2d's distribution among targets,
/// which is fixed as the spell is cast (`counters_divided`). Crashing Wave (three stun counters among tapped creatures its
/// controller's opponents control), Feast of the Victorious Dead and Blessing of Frost print it with +1/+1 counters among creatures
/// their controller controls.
pub fn distribute(g: &mut dyn Game, controller: PlayerId, source: ObjectId, among: &[ObjectId], kind: CounterKind, n: u8) -> Result<(), Suspend> {
    let puts = choose_shares(g, controller, source, among, kind, u32::from(n))?;
    g.add_counters_together(&puts);
    Ok(())
}

/// Where each of `n` `kind` counters goes among `among`, chosen as `distribute` asks it (CR 608.2d): by `controller`, one counter at a
/// time, not targeting, a lone creature taken without a question; nothing is put. One entry for each creature that gets any, with
/// its count, ready for one simultaneous placement (`Game::add_counters_together`). The question is asked in this one place for every card that has a
/// player divide counters among creatures as its effect resolves: `distribute` puts them (Crashing Wave, Feast of the Victorious
/// Dead, Blessing of Frost), Vastwood Hydra puts one for each it had, and Forgotten Ancient moves them off itself (CR 122.5: "you choose how many ... and onto which
/// creatures as the ability resolves", its ruling).
pub fn choose_shares(
    g: &mut dyn Game, controller: PlayerId, source: ObjectId, among: &[ObjectId], kind: CounterKind, n: u32,
) -> Result<Vec<(ObjectId, CounterKind, i32)>, Suspend> {
    let mut puts: Vec<(ObjectId, CounterKind, i32)> = Vec::new();
    for _ in 0..n {
        let chosen = match among {
            [] => break,
            [only] => Some(*only),
            _ => {
                let rule = select::Selection::of(select::exactly(1), &[select::CREATURE]).called("creature");
                choose::select(g, controller, source, Purpose::PutCounters(kind, 1), among.to_vec(), rule)?.first().copied()
            }
        };
        let Some(creature) = chosen else { continue };
        match puts.iter_mut().find(|(object, ..)| *object == creature) {
            Some((.., counters)) => *counters += 1,
            None => puts.push((creature, kind, 1)),
        }
    }
    Ok(puts)
}

fn player_puts_subtype_onto_battlefield<const SUBTYPE: u16>(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, put_by: Some(put_by), .. } = event else { return None };
    if to.is(ZoneKind::Battlefield) && q.chars(*new).has_subtype(crate::lands::word(q, asker.source, SUBTYPE)) {
        return Fired::about(Target::Player(*put_by));
    }
    None
}

/// Puts counters as `Game::add_counters_together_by` does and says which of the objects really got one: "each creature that had
/// counters put on it this way" (CR 608.2c). One that can't have them put on it, or whose counters a replacement took away (CR
/// 122.6, 614.1a), is not among them. Agitator Ant and Spectacular Showdown print it.
pub fn put_and_say_on_which(g: &mut dyn Game, puts: &[(PlayerId, ObjectId, CounterKind, i32)]) -> Vec<ObjectId> {
    let before: Vec<i32> = puts.iter().map(|&(_, id, kind, _)| g.obj(id).counters(kind)).collect();
    g.add_counters_together_by(puts);
    puts.iter().zip(before).filter(|&(&(_, id, kind, _), before)| g.obj(id).counters(kind) > before).map(|(&(_, id, ..), _)| id).collect()
}

/// "Move a counter from target [permanent] onto a second target [permanent]" (CR 122.5, 608.2d): the kind is chosen as the
/// ability resolves, among the kinds on the first (the rulings), and one counter of it is removed from the first and put onto
/// the second. If either target is illegal by now, no counter is removed or put (the rulings, CR 608.2b); a first permanent
/// with no counters has nothing to move. Which permanents the two targets may be is the card's own. Nesting Grounds and Leech
/// Bonder print it.
pub fn move_a_counter_from_first_target_onto_second(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(from), Some(onto)) = (crate::targets::object(g, item, 0), crate::targets::object(g, item, 1)) else { return Ok(()) };
    let Some(kind) = g.choose_counter_kind(item.controller, item.object, from)? else { return Ok(()) };
    g.move_counters(from, onto, kind, 1);
    Ok(())
}

/// "Remove a counter from target [permanent]" (CR 122.1, 608.2d): the kind is chosen as the ability resolves, among the kinds
/// on the permanent; one with no counters, or an illegal target (CR 608.2b), has nothing removed. Which permanents the target
/// may be is the card's own. Spinal Parasite and Thrull Parasite print it.
pub fn remove_a_counter_from_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let Some(kind) = g.choose_counter_kind(item.controller, item.object, permanent)? else { return Ok(()) };
    g.remove_counters(permanent, kind, 1);
    Ok(())
}

fn damage_player_unless_minus_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new(
        "PutCounter", "put a -1/-1 counter on a creature you control?",
        "If you don't, this deals 3 damage to you.", "Put a counter", "Take damage",
    ).no_default();
    let Some(player) = item.subject.player() else { return Ok(()) };
    let creatures = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    if may_pay_on_one(g, player, item.object, CounterKind::MinusOne, 1, creatures, &QUESTION)?.is_none() {
        g.damage(item.object, Target::Player(player), 3);
    }
    Ok(())
}

/// "Whenever a player puts a [land type] onto the battlefield, this enchantment deals 3 damage to that player unless they put a
/// -1/-1 counter on a creature they control" (CR 603.2, 118.12a, 120.3): the trigger's subject is the player who put it there.
/// `SUBTYPE` is a `Subtype` as `u16` (`lands::sub`), read through the words of the source's text (CR 612.2), and `text` is the
/// card's own. Thelon's Chant (Swamp) and Tourach's Chant (Forest) print it.
pub const fn damage_unless_counter_when_player_puts<const SUBTYPE: u16>(text: &'static str) -> AbilityDef {
    triggered(
        when_asked(EventMask::ZONE_CHANGE, player_puts_subtype_onto_battlefield::<SUBTYPE>),
        damage_player_unless_minus_counter,
        text,
    )
}
