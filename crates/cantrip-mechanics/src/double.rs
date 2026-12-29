//! Double (CR 701.10): to double the number of counters of a kind on a permanent is to put as many more of them on it as
//! it has (CR 701.10e, 122.8); to double a creature's power is to give it +X/+0 for the power X it has now, a negative
//! power getting -X/-0 (CR 701.10a-c); to double a player's life total is to gain or lose life until it is twice what it
//! was (CR 701.10d). Bristly Bill, Spine Sower, Court of Garenbrig and Scythecat Cub double +1/+1 counters; Legion
//! Leadership doubles power; Epic Fight and World War Hulk double power and toughness, Roar of Endless Song and Unnatural
//! Growth those of each creature you control; Live Long and Prosper doubles a
//! life total.

use cantrip_api::*;

/// Double the number of `kind` counters on each of `permanents`, each one's count read before any is doubled, and all the
/// counters put on at once (CR 608.2, 101.4: one event, CR 603.2c).
pub fn counters(g: &mut dyn Game, permanents: &[ObjectId], kind: CounterKind) {
    let puts: Vec<(ObjectId, CounterKind, i32)> =
        permanents.iter().map(|&id| (id, kind, g.obj(id).counters(kind))).filter(|&(_, _, n)| n > 0).collect();
    g.add_counters_together(&puts);
}

/// Double the number of each kind of counter on each of `permanents` (CR 701.10e): every count of every kind is read before
/// any is doubled, and all the counters are put on at once, as one event. Ultimate Spider-Man prints it.
pub fn each_kind_of_counter(g: &mut dyn Game, permanents: &[ObjectId]) {
    let mut puts: Vec<(ObjectId, CounterKind, i32)> = Vec::new();
    for &id in permanents {
        for kind in CounterKind::ALL {
            let have = g.obj(id).counters(kind);
            if have > 0 {
                puts.push((id, kind, have));
            }
        }
    }
    g.add_counters_together(&puts);
}

/// "Double the number of each kind of counter on [each of up to N] target [permanents]" (CR 701.10e, 608.2b): every target that
/// is still legal as the ability resolves, each count of each kind read before any is doubled and all the counters put on at
/// once. Chief Miles O'Brien (one target) and Zimone, Paradox Sculptor (up to two) print it.
pub fn each_kind_of_counter_on_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let targets = crate::targets::legal_objects(g, item);
    each_kind_of_counter(g, &targets);
    Ok(())
}

/// Double the number of each kind of counter `player` has (CR 701.10e): as many more of each kind as they have, every count read
/// before any is doubled and all of them given at once, as one event (CR 122.1, 603.2c). Aetheric Amplifier prints it.
pub fn each_kind_of_counter_of(g: &mut dyn Game, player: PlayerId) {
    let has = g.state().player(player);
    let more: Vec<(PlayerCounter, u32)> = PlayerCounter::ALL.into_iter().map(|kind| (kind, kind.on(has))).filter(|&(_, n)| n > 0).collect();
    g.give_player_counters(player, &more);
}

/// "Double the number of +1/+1 counters on target [creature]" (CR 701.10e, 608.2b): as many more on the first target as it has as
/// this resolves, none for one with none, and nothing if the target is no longer legal. Ornery Tumblewagg and Tanazir
/// Quandrix print it.
pub fn plus_one_counters_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    counters(g, &[creature], CounterKind::PlusOne);
    Ok(())
}

/// Double the number of `kind` counters on each creature `player` controls.
pub fn counters_on_creatures_you_control(g: &mut dyn Game, player: PlayerId, kind: CounterKind) {
    let creatures: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    counters(g, &creatures, kind);
}

/// Double `creature`'s power until end of turn, the power it has now read once and fixed (CR 608.2h).
pub fn power(g: &mut dyn Game, source: ObjectId, creature: ObjectId) {
    let power = g.chars(creature).power.unwrap_or(0);
    g.add_effect(source, creature, EffectKind::Pump(power, 0), Duration::EndOfTurn);
}

/// "Whenever [a creature attacks], double its power until end of turn" (CR 701.10a): the creature the trigger is about
/// (`StackItem::subject`) gets +X/+0 for the power it has as the ability resolves. Two-Handed Axe and Death Kiss print it.
pub fn its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        power(g, item.object, creature);
    }
    Ok(())
}

/// Double `player`'s life total (CR 701.10d): they gain or lose an amount of life such that their new life total is twice
/// its current value, so a player at 0 or less loses life equal to their life total's size (CR 107.1b). The gain or loss is
/// one event, which the effects that replace it see (Alhammarret's Archive, Boon Reflection, "players can't gain life").
pub fn life_total(g: &mut dyn Game, player: PlayerId) {
    let life = g.state().player(player).life;
    if life >= 0 {
        g.gain_life(player, life);
    } else {
        g.lose_life(player, -life);
    }
}

/// Double `creature`'s power and toughness until end of turn (CR 701.10a-b): +X/+Y for the power X and toughness Y it has
/// now, each read once and fixed (CR 608.2h); a negative value gives as much less (CR 701.10c: -X/+Y, +X/-Y or -X/-Y).
/// Epic Fight and World War Hulk print it.
pub fn power_and_toughness(g: &mut dyn Game, source: ObjectId, creature: ObjectId) {
    let chars = g.chars(creature);
    let (power, toughness) = (chars.power.unwrap_or(0), chars.toughness.unwrap_or(0));
    g.add_effect(source, creature, EffectKind::Pump(power, toughness), Duration::EndOfTurn);
}

/// "Double target creature's power and toughness until end of turn" (CR 701.10a-c): `power_and_toughness` of the first target, as it
/// is when the spell or ability resolves; nothing if it is no longer legal (CR 608.2b). Epic Fight, Tifa's Limit Break (Meteor
/// Strikes) and Nylea's Colossus print it.
pub fn target_creatures_power_and_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    power_and_toughness(g, item.object, creature);
    Ok(())
}

/// "Double the power of each [creature]" until end of turn over `creatures` (CR 701.10b-c), one instruction (CR 608.2c): every
/// creature's power is read before any is doubled (CR 608.2h) and each gets +X/+0 for its own X. Thrakkus the Butcher,
/// Double Trouble and God-Eternal Rhonas print it.
pub fn power_of_each(g: &mut dyn Game, source: ObjectId, creatures: &[ObjectId]) {
    let pumps: Vec<(ObjectId, i32)> = creatures.iter().map(|&id| (id, g.chars(id).power.unwrap_or(0))).collect();
    instruction(g, |g| {
        for (creature, power) in pumps {
            g.add_effect(source, creature, EffectKind::Pump(power, 0), Duration::EndOfTurn);
        }
    });
}

/// "Double the power and toughness of each creature you control until end of turn" over `creatures` (CR 701.10a-b), one
/// instruction (CR 608.2c): the doubling begins to apply to all of them at once, so every creature's power and toughness is
/// read before any is doubled (CR 608.2h) - one creature's doubling never changes what another's is read as, where its
/// power or toughness depends on the first one's. A negative value gives as much less (CR 701.10c). Roar of Endless Song,
/// Unnatural Growth and Zopandrel, Hunger Dominus print it.
pub fn power_and_toughness_of_each(g: &mut dyn Game, source: ObjectId, creatures: &[ObjectId]) {
    let pumps: Vec<(ObjectId, i32, i32)> = creatures
        .iter()
        .map(|&id| {
            let chars = g.chars(id);
            (id, chars.power.unwrap_or(0), chars.toughness.unwrap_or(0))
        })
        .collect();
    instruction(g, |g| {
        for (creature, power, toughness) in pumps {
            g.add_effect(source, creature, EffectKind::Pump(power, toughness), Duration::EndOfTurn);
        }
    });
}
