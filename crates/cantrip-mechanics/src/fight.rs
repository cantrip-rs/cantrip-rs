//! Fight (CR 701.14), the keyword action, for the spells and abilities that name two targets.

use cantrip_api::*;

use crate::targets;

/// "Target creature fights target creature" (CR 701.14a): the creatures `item` targeted in `first` and `second` each deal
/// damage equal to their power to the other, at once (not combat damage, CR 701.14d). If either target is an illegal
/// target as the spell or ability resolves, neither fights or deals damage (CR 701.14b); the verb itself checks that both
/// are still creatures on the battlefield. Bushwhack prints it; Mawloc and Wolverine, Fierce Fighter, whose one target is
/// fought by the source itself, call `Game::fight` directly. The damage dealt this way, for a card that asks about it.
pub fn targets_fight(g: &mut dyn Game, item: &StackItem, first: usize, second: usize) -> DamageResult {
    match (targets::object(g, item, first), targets::object(g, item, second)) {
        (Some(a), Some(b)) => g.fight(a, b),
        _ => DamageResult::default(),
    }
}

/// "[Target creature] fights [target creature]" (CR 701.14a-b, 608.2b) as a whole effect: `targets_fight` of the first target and
/// the second, which fight only if both are still legal targets. Ulvenwald Tracker, Bushwhack and Epic Fight print it.
pub fn first_target_fights_second(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    targets_fight(g, item, 0, 1);
    Ok(())
}

/// "That creature fights [up to one] target creature" (CR 701.14a-b, 608.2b) as a whole effect: the creature the trigger is about
/// (`StackItem::subject`) fights the ability's first target, if one was chosen and is still legal; the fight does nothing unless
/// both are still creatures on the battlefield. Gruul Ragebeast and Curse of the Werefox (its reflexive trigger) print it.
pub fn that_creature_fights_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let (Target::Object(creature), Some(prey)) = (item.subject, targets::object(g, item, 0)) {
        g.fight(creature, prey);
    }
    Ok(())
}

const THAT_MAY_FIGHT: Question = Question::new("Fight", "have that creature fight the target?", "", "Fight", "Don't fight");

/// "[When something happens to a creature,] you may have it fight target creature [you don't control]" (CR 701.14a-b, 608.2b,
/// 608.2d): "it" is the creature the trigger is about (`StackItem::subject`). The controller of the ability is asked as it
/// resolves, and only while that creature is still a creature on the battlefield: with it gone, or no longer a creature,
/// neither would fight, so there is nothing to choose. An illegal target stops the ability resolving. Temur War Shaman and
/// Frontier Siege print it.
pub fn may_have_that_creature_fight_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(it) = item.subject else { return Ok(()) };
    if g.is_on_battlefield(it) && g.chars(it).is(CardType::Creature) && crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&THAT_MAY_FIGHT))? {
        that_creature_fights_first_target(g, item)?;
    }
    Ok(())
}

/// "[This creature] fights up to one [other] target creature" (CR 701.14a-b, 608.2b) as a whole effect: the ability's first target,
/// if one was chosen and is still legal as it resolves, fights the source; the fight does nothing unless both are still creatures
/// on the battlefield (a source that left and came back is a new object, CR 400.7). Mind Meanderer, Wolverine, Fierce Fighter,
/// Clive, Ifrit's Dominant's chapter I and Agatha's Champion print it.
pub fn this_fights_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(prey) = targets::object(g, item, 0) {
        g.fight(item.object, prey);
    }
    Ok(())
}

/// "Whenever a creature you control fights" (CR 701.14a, 603.2): once for each of your creatures that fights, that creature the subject;
/// with `once_per_batch`, "whenever one or more creatures you control fight". Foe-Razer Regent and Neyith of the Dire Hunt print it.
pub fn creature_you_control_fights(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Fought { creature, .. } if q.controller(*creature) == me.controller => Fired::about(Target::Object(*creature)),
        _ => None,
    }
}

const THIS_MAY_FIGHT: Question = Question::new("Fight", "have {source} fight that creature?", "Chosen as the ability resolves", "Fight", "Don't");

/// "You may have [this creature] fight [that creature]" (CR 701.14a-b, 608.2d): the source's controller chooses as the ability
/// resolves, and only on a yes do the source and `prey` fight; the fight does nothing unless both are still creatures on the
/// battlefield (CR 701.14b). Kraul Harpooner and Skophos Maze-Warden print it about a creature found another way, and Grothama,
/// All-Devouring gives it to other creatures.
pub fn may_have_this_fight(g: &mut dyn Game, item: &StackItem, prey: ObjectId) -> Result<(), Suspend> {
    if crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&THIS_MAY_FIGHT))? {
        g.fight(item.object, prey);
    }
    Ok(())
}

/// "[When this creature enters,] you may have it fight [another] target creature [you don't control]" (CR 701.14a-b, 608.2b, 608.2d): the
/// target is chosen as the ability goes on the stack and the fight as it resolves; with the target illegal by then the ability does not
/// resolve, and with the source gone neither creature fights. Affectionate Indrik, Somberwald Stag, Atzocan Archer and Foe-Razer Regent print it.
pub fn may_have_this_fight_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(prey) = targets::object(g, item, 0) else { return Ok(()) };
    may_have_this_fight(g, item, prey)
}

/// "[This creature] fights [up to one] target creature [an opponent controls / you don't control]. If that creature would die this turn,
/// exile it instead" (CR 701.14, 614.1a, 608.2b): the exile replacement is the ability's own effect on the target, made whether or not
/// the fight happens, so with the source no longer a creature on the battlefield nothing fights (CR 701.14b) and the target is still
/// exiled if it dies this turn (the Faunsbane Troll ruling). The replacement is the card's first granted replacement
/// (`EXILE_INSTEAD_OF_DYING`). With no target, or one no longer legal, nothing happens. Mawloc and Faunsbane Troll print it.
pub fn this_fights_target_exiling_it_if_it_would_die(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.target_count == 0 || !g.target_legal(item, 0) {
        return Ok(());
    }
    let Target::Object(prey) = item.target(0) else { return Ok(()) };
    crate::replacements::exile_if_it_would_die(g, item, 0, prey);
    g.fight(item.object, prey);
    Ok(())
}

/// "Put `N` +1/+1 counters on target creature you control. [Then] it fights target creature an opponent controls." (CR 122.1,
/// 701.14, 608.2b-c): the creature is the spell's first target and the one fought its second, each judged as the spell resolves.
/// With the first gone nothing is put on and nothing fights; with only the second gone the counters are still put on and no
/// fight happens. The counters come first, so the fight is with the power they give (CR 608.2c). Troll Negotiations (two) and
/// Kapow! (one) print it.
pub fn plus_one_counters_on_first_target_then_it_fights_second<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, N);
    }
    g.end_sentence();
    targets_fight(g, item, 0, 1);
    Ok(())
}

/// "Put `N` +1/+1 counters on target creature you control. [Then] it deals damage equal to its power to target creature an opponent
/// controls." (CR 122.1, 120.3, 608.2b-c): the creature is the spell's first target and the one hit its second, each judged as the
/// spell resolves. With the first gone nothing is put on and nothing is dealt; with only the second gone the counters are still put
/// on. The counters come first, so the damage is the power they give (CR 608.2c). Knockout Maneuver and Felling Blow print it.
pub fn plus_one_counters_on_first_target_then_it_bites_second<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, N);
    }
    g.end_sentence();
    targets_bite(g, item, 0, 1);
    Ok(())
}

/// "Enchanted creature fights up to one target creature an opponent controls" / "equipped creature fights ..." (CR 701.14), the
/// ability's first target being the one fought. The enchanted or equipped creature is the one the source is attached to as the
/// ability resolves, or, if the source has left the battlefield by then, the one it was attached to as it left (CR 608.2h). The
/// fight does nothing unless both are creatures on the battlefield (CR 701.14b); with no target chosen, or the target gone,
/// there is nothing to fight. Meltstrider's Resolve and Novel Nunchaku print it.
pub fn attached_creature_fights_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(prey) = targets::object(g, item, 0) else { return Ok(()) };
    if let Some(attached) = g.obj(item.object).attached_to {
        g.fight(attached, prey);
    }
    Ok(())
}

/// "Target creature you control gets +P/+T until end of turn. Then it fights up to one target creature [an opponent controls / you don't
/// control]" (CR 611.2a, 608.2c, 701.14): the creature is the spell's first target and the one fought its second, each judged as the
/// spell resolves (CR 608.2b). The pump comes first and ends a sentence, so the fight is with the power it gives; with no second
/// target, or a gone one, only the pump happens, and with the first gone nothing does (CR 701.14b). Chelonian Tackle (+0/+10) and
/// Primal Might (+X/+X) print it.
pub fn pump_first_target_then_it_fights_second(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32) {
    if let Some(creature) = targets::object(g, item, 0) {
        crate::pump(g, item.object, creature, power, toughness);
    }
    g.end_sentence();
    targets_fight(g, item, 0, 1);
}

/// "Target creature you control gets +P/+T until end of turn. Then it deals damage equal to its power to [up to one] target creature [an
/// opponent controls / you don't control]" (CR 611.2a, 608.2c, 120.3): the creature is the spell's first target and the victim its second,
/// each judged as the spell resolves (CR 608.2b). The pump comes first and ends a sentence, so the damage is the power it gives; with
/// no second target, or a gone one, only the pump happens, and with the first gone nothing does. Assert Perfection (+1/+0) and
/// Rabid Gnaw print it.
pub fn pump_first_target_then_it_bites_second(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32) {
    if let Some(creature) = targets::object(g, item, 0) {
        crate::pump(g, item.object, creature, power, toughness);
    }
    g.end_sentence();
    targets_bite(g, item, 0, 1);
}

/// "Each [creature] deals damage to itself equal to its power" (CR 120.3, 608.2c, 608.2h): each of `creatures` is the source
/// and the recipient of its own damage, so its own abilities (lifelink, deathtouch) count and protection from itself prevents
/// it; every power is read before any damage is dealt and all of it is dealt at once (CR 101.4). A power of 0 or less deals
/// none (CR 107.1b, 120.8). The Akroan War (each tapped creature) and Wave of Reckoning print it.
pub fn each_damages_itself(g: &mut dyn Game, creatures: &[ObjectId]) {
    let hits: Vec<(ObjectId, Target, u32)> =
        creatures.iter().map(|&id| (id, Target::Object(id), damage_equal_to_power(g, id))).filter(|&(_, _, n)| n > 0).collect();
    g.damage_together(&hits);
}

/// "[Creature] deals damage equal to its power to [target]" (CR 120.3, 609.7, 120.8): one-sided, the creature being the
/// source of the damage, so its abilities (lifelink, deathtouch) and colors count. Its power is read now, as the spell or
/// ability resolves (CR 608.2c); a creature with no power deals none. Hard-Hitting Question and Archdruid's Charm print it.
pub fn bite(g: &mut dyn Game, creature: ObjectId, victim: ObjectId) {
    let power = damage_equal_to_power(g, creature);
    if power > 0 {
        g.damage(creature, Target::Object(victim), power);
    }
}

/// "Damage equal to its power" (CR 120.3, 608.2h): the power `creature` has now, as the spell or ability resolves, as an amount
/// of damage - none for a creature with no power or a negative one (CR 120.8). `bite`, `this_deals_its_power_to_first_target`,
/// Chocobo Kick and Self-Destruct use it.
pub fn damage_equal_to_power(q: &dyn Query, creature: ObjectId) -> u32 {
    q.chars(creature).power.unwrap_or(0).max(0) as u32
}

/// "This creature deals damage equal to its power to [target]" (CR 120.3, 608.2b, 608.2h): the ability's source deals its first
/// target, a player or a permanent, damage equal to the power the source has as this resolves, or last had if it has left the
/// battlefield (CR 113.7a). An illegal target is dealt none. Juri, Master of the Revue, Iron Fist, Living Weapon and Blazing Bomb
/// print it.
pub fn this_deals_its_power_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = damage_equal_to_power(g, item.object);
    crate::damage_target(g, item, 0, power);
    Ok(())
}

/// "Target creature you control deals damage equal to its power to each of [the other targets]" (CR 120.2, 609.7, 608.2b): the first
/// target deals every later target still legal that much damage, all at once and by the creature, its power read once as this
/// resolves. With the creature no longer a legal target nothing is dealt. Betrayal at the Vault and Spinning Wheel Kick print it.
pub fn first_target_deals_its_power_to_each_other_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = damage_equal_to_power(g, creature);
    if power == 0 {
        return Ok(());
    }
    let hits: Vec<(ObjectId, Target, u32)> =
        (1..item.target_count as usize).filter_map(|slot| targets::object(g, item, slot)).map(|victim| (creature, Target::Object(victim), power)).collect();
    g.damage_together(&hits);
    Ok(())
}

/// "Target creature you control deals damage equal to its power to target [creature]" (CR 120.3, 609.7, 608.2b): the creature
/// `item` targeted in `source_slot` bites the object targeted in `victim_slot` (`bite`). Each target is judged as the spell resolves:
/// if either is illegal then, no damage is dealt, a creature that is not a legal target being no source and nothing left to deal
/// it to. Compel Brutality's first mode, Hard-Hitting Question and Quarrel print it.
pub fn targets_bite(g: &mut dyn Game, item: &StackItem, source_slot: usize, victim_slot: usize) {
    if let (Some(creature), Some(victim)) = (targets::object(g, item, source_slot), targets::object(g, item, victim_slot)) {
        bite(g, creature, victim);
    }
}

/// "Target creature you control deals damage equal to its power to target [creature or planeswalker]" as a whole effect
/// (CR 120.3, 609.7, 608.2b): `targets_bite` from the first target to the second. Giantfall, Hard-Hitting Question, Quarrel,
/// Tenderize, Compel Brutality and Vivien, Arkbow Ranger print it.
pub fn first_target_bites_second(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    targets_bite(g, item, 0, 1);
    Ok(())
}

/// "Target creature deals damage to itself equal to its power" (CR 120.3, 608.2b, 608.2c): the creature is both the source
/// and the recipient of the damage, so its own abilities (lifelink, deathtouch) count, and its power is read as the spell
/// resolves (`bite`). A target that is no longer legal takes nothing (CR 608.2b). Repentance, Inner Struggle, Justice Strike,
/// Wrack with Madness and Kiku's Shadow print it.
pub fn targets_damage_itself(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        bite(g, creature, creature);
    }
    Ok(())
}

/// "This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature"
/// (CR 120.3, 608.2c, 608.2h): `bite` each way, one after the other, so the target's power is read after the first damage. A
/// source that has left the battlefield still deals its damage, with the power it last had (CR 113.7a), and an illegal target neither
/// deals nor is dealt any (CR 608.2b; the rulings of 2004-10-04). Karplusan Yeti, Gargantuan Gorilla, Stalking Yeti, Cyclops Gladiator (if its controller
/// chooses to) and Durkwood Tracker (only while it is on the battlefield) print it.
pub fn this_and_first_target_bite_each_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    bite(g, item.object, target);
    g.end_sentence();
    bite(g, target, item.object);
    Ok(())
}

/// "One or two target creatures you control each deal damage equal to their power to target creature an opponent controls"
/// (CR 120.2, 120.3, 120.4b, 608.2b): the targets before the last are the sources, the last the recipient. The powers are read as
/// this resolves and all the damage is dealt together; a source that is no longer a legal target deals none, and with the
/// recipient illegal nothing is dealt. Common Goal, Graceful Takedown and Terrific Team-Up print it.
pub fn targets_each_bite_last(g: &mut dyn Game, item: &StackItem) {
    let recipient_slot = item.target_count as usize - 1;
    let Some(recipient) = targets::object(g, item, recipient_slot) else { return };
    let hits: Vec<(ObjectId, Target, u32)> = (0..recipient_slot)
        .filter_map(|slot| {
            let source = targets::object(g, item, slot)?;
            let power = g.chars(source).power.unwrap_or(0).max(0) as u32;
            Some((source, Target::Object(recipient), power))
        })
        .collect();
    g.damage_together(&hits);
}

/// "Target creature you control deals damage equal to twice its power to target [creature]" as a whole effect (CR 120.3, 609.7,
/// 608.2b): `first_target_bites_second` with the damage doubled. The power is read as the spell resolves (CR 608.2c), a creature
/// with none (or less) dealing none (CR 120.8); twice a positive 32-bit power fits an unsigned one. If either target is illegal
/// then, no damage is dealt. Punishing Punch and Polliwallop print it.
pub fn first_target_bites_second_for_twice_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let (Some(creature), Some(victim)) = (targets::object(g, item, 0), targets::object(g, item, 1)) {
        let power = damage_equal_to_power(g, creature);
        if power > 0 {
            g.damage(creature, Target::Object(victim), 2 * power);
        }
    }
    Ok(())
}

/// "[Creature] deals damage equal to its power to each other creature" (CR 120.3, 608.2h, 120.8): the creature is the source (so its
/// abilities and colors count), its power is the one it has as the spell resolves, and every other creature on the battlefield, whoever
/// controls it, is dealt that much at once; a creature with no power deals none. Nibelheim Aflame and Waltz of Rage print it.
pub fn deals_damage_equal_to_its_power_to_each_other_creature(g: &mut dyn Game, creature: ObjectId) {
    let power = damage_equal_to_power(g, creature);
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != creature && g.chars(id).is(CardType::Creature))
        .map(|id| (creature, Target::Object(id), power))
        .collect();
    g.damage_together(&hits);
}

fn power_of_this(q: &dyn Query, asker: &Asker, _x: u32) -> u32 {
    damage_equal_to_power(q, asker.source)
}

/// "[This creature] deals damage equal to its power divided as you choose among [targets]" (CR 601.2d, 603.3d): the total is the
/// source's power as the ability is announced, or as it last was on the battlefield if it has left by then (CR 113.7a, 608.2h). It is
/// locked in there, whatever the power is later; no power, or a negative one, divides nothing (CR 107.1b). Living Inferno and Orca,
/// Siege Demon print it.
pub const POWER_OF_THIS_DIVIDED: Divide = Divide { total: TargetSpec::COUNTED, reads: Some(power_of_this) };

/// "[This] deals [that much] damage divided as you choose among any number of target creatures. Each of those creatures deals damage equal
/// to its power to [this]": the division is dealt first (CR 608.2c), then every target still legal deals its damage back, all at once
/// (CR 120.3), at the power it has then. Living Inferno and Polukranos, World Eater print it.
pub fn divided_damage_then_each_strikes_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::effects::damage_divided_among_targets(g, item)?;
    g.end_sentence();
    let hits: Vec<(ObjectId, Target, u32)> = crate::targets::legal_objects(g, item)
        .into_iter()
        .map(|creature| (creature, Target::Object(item.object), damage_equal_to_power(g, creature)))
        .collect();
    g.damage_together(&hits);
    Ok(())
}
