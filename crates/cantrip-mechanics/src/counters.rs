//! Putting counters on a creature its controller chooses as an effect resolves, and counting those on a permanent.

use crate::{choose, select, targets};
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
/// with no number to announce; with none on it the cost removes none, and is paid. Its part's number is
/// 0, as no counter has to be there, or be one that can be removed, for it to be paid. `words` says it with the kind. How many were removed is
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

/// `chosen::BLIGHT`'s payment under the words of a text that does not say "blight", and asked in them.
static PUT_A_MINUS_ONE: pay::PayRule = pay::PayRule {
    words: |_, _| "Put a -1/-1 counter on a creature you control".into(),
    told: Some((CostPaymentKind::Counters, Purpose::PutCounters(CounterKind::MinusOne, 1))),
    ..pay::chosen::BLIGHT
};

/// "Put a -1/-1 counter on a creature you control" as a cost (CR 118.3, 122.1): the creature is chosen as the cost is paid, among those that
/// can have the counter, and with none it can't be paid. The same payment as blight 1, and not blighting: that is a keyword action these
/// texts do not use (CR 701.68a), so nothing that asks whether or how much a cost blights counts it. Wandering Mage and Lethal Sting print it.
pub const PUT_A_MINUS_ONE_ON_A_CREATURE_YOU_CONTROL: Cost =
    Cost { parts: pay::PayParts::one_of(&PUT_A_MINUS_ONE, 1, CounterKind::MinusOne), ..Cost::NONE };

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

/// "Distribute `n` `kind` counters among any number of `among`" (CR 107.1c, 608.2d): where each counter goes, as `choose_shares` asks
/// it, but `controller` may choose none of them, even a lone one, and then no counter is put. That is the first question's answer: once
/// a creature is chosen all `n` are distributed, for the effect says how many (CR 608.2c, 609.3). Stumpsquall Hydra's ruling reads the
/// same words so ("any number of commanders, including none of them"). It is not 601.2d's distribution among targets, which is fixed as
/// the spell is cast (`counters_divided`). Crashing Wave, Feast of the Victorious Dead and Blessing of Frost print it.
pub fn choose_shares_among_any_number(
    g: &mut dyn Game, controller: PlayerId, source: ObjectId, among: &[ObjectId], kind: CounterKind, n: u32,
) -> Result<Vec<(ObjectId, CounterKind, i32)>, Suspend> {
    if n == 0 || among.is_empty() {
        return Ok(Vec::new());
    }
    let Some(first) = choose_share(g, controller, source, among, kind, select::up_to(1))? else { return Ok(Vec::new()) };
    shares_after(g, controller, source, among, kind, n - 1, vec![(first, kind, 1)])
}

/// Where each of `n` `kind` counters goes among `among` (CR 608.2d), every one of them: chosen by `controller` as the effect resolves,
/// one counter at a time, not targeting, a lone creature taken without a question; nothing is put. A creature may get several, and one
/// that gets none is not chosen. One entry for each creature that gets any, with its count, ready for one simultaneous placement
/// (`Game::add_counters_together`: one event, so a "one or more counters" ability triggers once). It is for a player who can't choose
/// no creature here: Awaken the Maelstrom's "among one, two, or three creatures", Vastwood Hydra once its "you may" is taken, and
/// Forgotten Ancient once the number it moves is chosen (CR 122.5). "Among any number of" is `choose_shares_among_any_number`.
pub fn choose_shares(
    g: &mut dyn Game, controller: PlayerId, source: ObjectId, among: &[ObjectId], kind: CounterKind, n: u32,
) -> Result<Vec<(ObjectId, CounterKind, i32)>, Suspend> {
    shares_after(g, controller, source, among, kind, n, Vec::new())
}

/// `puts` with where each of `n` more counters goes.
fn shares_after(
    g: &mut dyn Game, controller: PlayerId, source: ObjectId, among: &[ObjectId], kind: CounterKind, n: u32,
    mut puts: Vec<(ObjectId, CounterKind, i32)>,
) -> Result<Vec<(ObjectId, CounterKind, i32)>, Suspend> {
    for _ in 0..n {
        let chosen = match among {
            [] => None,
            [only] => Some(*only),
            _ => choose_share(g, controller, source, among, kind, select::exactly(1))?,
        };
        let Some(creature) = chosen else { break };
        match puts.iter_mut().find(|(object, ..)| *object == creature) {
            Some((.., counters)) => *counters += 1,
            None => puts.push((creature, kind, 1)),
        }
    }
    Ok(puts)
}

/// The creature one counter goes on.
fn choose_share(
    g: &mut dyn Game, controller: PlayerId, source: ObjectId, among: &[ObjectId], kind: CounterKind, count: select::Count,
) -> Result<Option<ObjectId>, Suspend> {
    // `among` is what the effect may choose from, filtered by the caller: creatures, or Invoke Justice's "creatures and/or Vehicles"
    // (CR 301.7a), an uncrewed Vehicle being no creature.
    let called = if among.iter().all(|&id| g.chars(id).is(CardType::Creature)) { "creature" } else { "creature or Vehicle" };
    let rule = select::Selection::of(count, &[]).called(called);
    Ok(choose::select(g, controller, source, Purpose::PutCounters(kind, 1), among.to_vec(), rule)?.first().copied())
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
/// ability resolves, among the kinds on the first (the rulings) that can be moved, and one counter of it is removed from the first and put onto
/// the second. If either target is illegal by now, no counter is removed or put (the rulings, CR 608.2b); a first permanent
/// with no counters has nothing to move. Which permanents the two targets may be is the card's own. Nesting Grounds and Leech
/// Bonder print it.
pub fn move_a_counter_from_first_target_onto_second(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(from), Some(onto)) = (crate::targets::object(g, item, 0), crate::targets::object(g, item, 1)) else { return Ok(()) };
    let Some(kind) = g.choose_counter_kind_to_remove(item.controller, item.object, from, Some(onto))? else { return Ok(()) };
    g.move_counters(from, onto, kind, 1);
    Ok(())
}

/// "Move any number of counters from [these permanents] onto [that one]" (CR 122.5, 608.2d): the controller chooses as the ability
/// resolves which of the counters on each of `from`, of any kinds and how many of each, from none to all of them, and each is
/// removed and put onto `onto`, together by one instruction (`Game::move_counters_together`): a kind `onto` can't have put on it stays
/// where it was. Nothing is asked when none of them has a counter. Resourceful Defense and Slippery Bogbonder print it.
pub fn move_any_number_onto(g: &mut dyn Game, item: &StackItem, from: &[ObjectId], onto: ObjectId) -> Result<(), Suspend> {
    let mut pools: Vec<CounterPool> = Vec::new();
    for &object in from {
        pools.extend(g.obj(object).counter_kinds().map(|(kind, count)| CounterPool { object, kind, count: count as u32 }));
    }
    move_any_number_of(g, item, pools, onto)
}

/// `move_any_number_onto` of the counters in `pools` alone, each a kind there is on a permanent. Aetherborn Marauder moves only +1/+1
/// counters.
pub fn move_any_number_of(g: &mut dyn Game, item: &StackItem, pools: Vec<CounterPool>, onto: ObjectId) -> Result<(), Suspend> {
    if pools.is_empty() {
        return Ok(());
    }
    let total = pools.iter().map(|pool| pool.count).sum();
    // The core has checked the answer against the question: it is the counters chosen, which are moved onto `onto` rather than removed.
    let Answer::Counters(chosen) = g.ask(item.controller, RequestKind::RemoveCounters { source: item.object, pools, total, up_to: true, onto: Some(onto) })? else { return Ok(()) };
    let moves: Vec<_> = chosen.into_iter().map(|(object, kind, n)| (object, onto, kind, n as i32)).collect();
    g.move_counters_together(&moves);
    Ok(())
}

/// "Remove any number of counters from among [permanents]" (CR 122.1, 608.2d): the controller chooses as the ability resolves
/// which of the counters in `pools`, from none to all of them, and they come off together. A counter that can't be removed (CR 101.2:
/// Fear of Sleep Paralysis) isn't offered. The number that came off, which is what "this way" or "if you do" counts. Nothing is asked
/// when there is none. Eventide's Shadow and Galloping Lizrog print it.
pub fn remove_any_number(g: &mut dyn Game, item: &StackItem, mut pools: Vec<CounterPool>) -> Result<i32, Suspend> {
    pools.retain(|pool| g.can_remove_counters(pool.object, pool.kind));
    if pools.is_empty() {
        return Ok(0);
    }
    let total = pools.iter().map(|pool| pool.count).sum();
    // The core has checked the answer against the question: it is the counters chosen.
    let Answer::Counters(taken) = g.ask(item.controller, RequestKind::RemoveCounters { source: item.object, pools, total, up_to: true, onto: None })? else { return Ok(0) };
    let before: Vec<i32> = taken.iter().map(|&(object, kind, _)| g.obj(object).counters(kind)).collect();
    let parts: Vec<Together> = taken.iter().map(|&(from, kind, count)| Together::RemoveCounters { from, kind, count }).collect();
    g.together(&parts);
    Ok(taken.iter().zip(before).map(|(&(object, kind, _), had)| had - g.obj(object).counters(kind)).sum())
}

/// The kinds of counters on permanents `player` controls (CR 122.1), each once, in the order found. Aven Courier and Bribe Taker ask it.
pub fn kinds_on_permanents_of(q: &dyn Query, player: PlayerId) -> Vec<CounterKind> {
    let mut kinds: Vec<CounterKind> = Vec::new();
    for id in q.permanents_of(player) {
        for (kind, _) in q.obj(id).counter_kinds() {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    kinds
}

/// "Remove a counter from target [permanent]" (CR 122.1, 608.2d): the kind is chosen as the ability resolves, among the kinds
/// on the permanent that can be removed; one with no counters, or an illegal target (CR 608.2b), has nothing removed. Which permanents the target
/// may be is the card's own. Spinal Parasite and Thrull Parasite print it.
pub fn remove_a_counter_from_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let Some(kind) = g.choose_counter_kind_to_remove(item.controller, item.object, permanent, None)? else { return Ok(()) };
    g.remove_counters(permanent, kind, 1);
    Ok(())
}

/// "For each kind of counter on target permanent or player, give that permanent or player another counter of that kind." (CR 122.1,
/// 122.6, 608.2b): one more of every kind it has as the ability resolves, each kind counted once however many counters of it there
/// are; a player's counters are poison, energy, experience, rad and contract (CR 122.1). The permanent's are put on at once as one
/// placement, and the player's by this ability's controller, who gives them (CR 122.6a). A target that is gone, or has no counters,
/// gets none. Skyship Plunderer and Powerful Broker print it.
pub fn give_target_another_of_each_kind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(object) = targets::object(g, item, 0) {
        let have = g.obj(object).counter_array();
        let puts: Vec<(ObjectId, CounterKind, i32)> =
            CounterKind::ALL.into_iter().filter(|&kind| have[kind as usize] > 0).map(|kind| (object, kind, 1)).collect();
        g.add_counters_together(&puts);
        return Ok(());
    }
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let (poison, energy, experience, rad, contract) = {
        let counters = g.state().player(player);
        (counters.poison() > 0, counters.energy() > 0, counters.experience() > 0, counters.rad() > 0, counters.contract() > 0)
    };
    if poison {
        g.give_poison(player, 1);
    }
    if energy {
        g.change_energy(player, 1);
    }
    if experience {
        g.give_experience(player, 1);
    }
    if rad {
        g.give_rad(player, 1);
    }
    if contract {
        g.give_contract(player, 1);
    }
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
