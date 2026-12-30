//! Exchange (CR 701.12): the keyword action, for life totals (CR 701.12c), for control of permanents and spells
//! (CR 701.12b), and for the powers of two creatures.

use cantrip_api::*;

/// `a` and `b` exchange life totals (CR 701.12c): each gains or loses the amount of life needed to equal the other's previous
/// total, and replacement effects may modify those gains and losses. If the entire exchange can't be completed, no part of it
/// occurs (CR 701.12a): a player who can't gain life can't be given a higher total, and one who can't lose life can't be given
/// a lower one (CR 119.7, 119.8). The life `a` lost this way, by the totals before and after (none if `a` gained life, nothing
/// was exchanged, or a replacement effect stopped the loss).
pub fn life_totals(g: &mut dyn Game, a: PlayerId, b: PlayerId) -> u32 {
    if !could_exchange_life_totals(g, a, b) {
        return 0;
    }
    let (before_a, before_b) = (g.state().player(a).life, g.state().player(b).life);
    let (gainer, loser) = if before_a < before_b { (a, b) } else { (b, a) };
    let difference = (before_a - before_b).abs();
    // One simultaneous change of both life totals (CR 701.12c, 101.4): replaced in APNAP order before either changes, and
    // announced together.
    g.together(&[Together::Life { player: loser, amount: -difference }, Together::Life { player: gainer, amount: difference }]);
    (before_a - g.state().player(a).life).max(0).unsigned_abs()
}

/// Whether `a` and `b` could exchange life totals (`life_totals`): the one with less can gain life and the other can lose it, or their totals are equal (CR
/// 701.12a, 119.7, 119.8). Asked before an exchange that may be made is offered, as an impossible one can't be chosen (CR 608.2d).
/// Mister Negative and Axis of Mortality offer one.
pub fn could_exchange_life_totals(g: &dyn Game, a: PlayerId, b: PlayerId) -> bool {
    let (gainer, loser) = match g.state().player(a).life.cmp(&g.state().player(b).life) {
        std::cmp::Ordering::Less => (a, b),
        std::cmp::Ordering::Equal => return true,
        std::cmp::Ordering::Greater => (b, a),
    };
    g.can_gain_life(gainer) && g.can_lose_life(loser)
}

/// The characteristic of a creature an exchange with a life total reads and sets (CR 701.12g).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stat {
    Power,
    Toughness,
}

/// `player`'s life total and `object`'s power or toughness `stat` are exchanged (CR 701.12g): the player gains or loses the
/// amount of life necessary to equal the value, replacement effects may modify that gain or loss, and the object's value
/// becomes the life total the player had, a continuous effect that sets it (CR 613.4b) with no end. The value is read as
/// the exchange happens: if `object` is not on the battlefield, or is phased out (treated as though it does not exist,
/// CR 702.26b), or has no such characteristic (a noncreature permanent has no power or toughness, CR 208.3 - not 0), there is
/// no value, the exchange can't be completed and no part of it occurs (CR 701.12a). Likewise if the player can't gain life to
/// reach a higher value or can't lose life to reach a lower one (CR 119.7, 119.8). Returns whether the exchange happened.
/// Evra, Halcyon Witness (power), Tree of Redemption (toughness) and Tree of Perdition (an opponent's life, toughness) print it.
pub fn life_total_with_value(g: &mut dyn Game, player: PlayerId, object: ObjectId, stat: Stat) -> bool {
    if !is_live(g, object) || !g.obj(object).zone.is(ZoneKind::Battlefield) {
        return false;
    }
    let chars = g.chars(object);
    let Some(value) = (match stat {
        Stat::Power => chars.power,
        Stat::Toughness => chars.toughness,
    }) else {
        return false;
    };
    let before = g.state().player(player).life;
    if (value > before && !g.can_gain_life(player)) || (value < before && !g.can_lose_life(player)) {
        return false;
    }
    g.set_life_total(player, value);
    let kind = match stat {
        Stat::Power => EffectKind::SetPower(before),
        Stat::Toughness => EffectKind::SetToughness(before),
    };
    g.add_effect(object, object, kind, Duration::Indefinite);
    true
}

/// "Exchange control of this [permanent] and target [permanent]" (CR 701.12a-b): `item`'s source and its first target. With the
/// source gone, or no legal target, none of it happens. Whether they were exchanged, for an "if you do" or "if you don't".
/// `control_of_this_and_target` is the whole instruction; Gilded Drake, Volatile Stormdrake and Conjured Currency read the answer or ask first.
pub fn this_for_target(g: &mut dyn Game, item: &StackItem) -> bool {
    crate::targets::object(g, item, 0).is_some_and(|target| g.exchange_control(item.object, item.object, target))
}

/// "Exchange control of this [permanent] and target [permanent]" as the whole effect of an ability (`this_for_target`). Avarice Totem,
/// Eyes Everywhere and Phyrexian Infiltrator print it.
pub fn control_of_this_and_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_for_target(g, item);
    Ok(())
}

const EXCHANGE: Question = Question::new("Exchange", "exchange control of those permanents?", "Chosen as the ability resolves", "Exchange", "Don't");

/// Whether the controllers of two permanents could exchange control of them (CR 701.12a-b, `Game::exchange_control`): both on the
/// battlefield, two players controlling them, and neither player kept from gaining control of the other's (CR 101.2). Asked before
/// an exchange that may be made is offered, as an impossible one can't be chosen (CR 608.2d).
fn could_exchange_control(g: &dyn Game, first: ObjectId, second: ObjectId) -> bool {
    let there = |id: ObjectId| is_live(g, id) && g.is_on_battlefield(id);
    if !there(first) || !there(second) {
        return false;
    }
    let (a, b) = (g.controller(first), g.controller(second));
    a != b && !g.cant_gain_control(b, first) && !g.cant_gain_control(a, second)
}

/// "You may exchange control of [target A] and [target B]" (CR 701.12a-b, 608.2d): `control_of_two_targets`, its controller choosing as the
/// ability resolves. Nothing is asked with a target illegal or no exchange possible (`could_exchange_control`). Kitsune,
/// Dragon's Daughter, Chromeshell Crab, Daring Thief, Puca's Mischief, Spawnbroker and The Trickster-God's Heist print it.
pub fn may_exchange_control_of_two_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(first), Some(second)) = (crate::targets::object(g, item, 0), crate::targets::object(g, item, 1)) else { return Ok(()) };
    if could_exchange_control(g, first, second) && crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXCHANGE))? {
        g.exchange_control(item.object, first, second);
    }
    Ok(())
}

/// "You may exchange control of this [permanent] and target [permanent]" (CR 701.12a-b, 608.2d): `control_of_this_and_target`, its
/// controller choosing as the ability resolves. Nothing is asked with the target illegal or no exchange possible (`could_exchange_control`).
/// Conjured Currency prints it.
pub fn may_exchange_control_of_this_and_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if could_exchange_control(g, item.object, target) && crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXCHANGE))? {
        this_for_target(g, item);
    }
    Ok(())
}

/// Who controls a spell on the stack (CR 112.2), if `id` is one.
pub fn spell_controller(q: &dyn Query, id: ObjectId) -> Option<PlayerId> {
    q.state().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == id).map(|i| i.controller)
}

/// Control of `spell`, on the stack, and of `permanent` are exchanged by an effect of `source` (CR 701.12a-b, 112.2): the spell changes
/// hands on the stack, and the permanent by an effect of control with no end (CR 613.1b). All or nothing: with the spell or the
/// permanent gone, both controlled by one player, or a player who can't gain control of the permanent (CR 101.2), nothing
/// changes hands. Whether it happened. Sudden Substitution and Perplexing Chimera print it.
pub fn spell_and_permanent(g: &mut dyn Game, source: ObjectId, spell: ObjectId, permanent: ObjectId) -> bool {
    if !is_live(g, permanent) || !g.is_on_battlefield(permanent) {
        return false;
    }
    let Some(spell_by) = spell_controller(g, spell) else { return false };
    let permanent_by = g.controller(permanent);
    if spell_by == permanent_by || g.cant_gain_control(spell_by, permanent) {
        return false;
    }
    // One exchange (CR 701.12a).
    instruction(g, |g| {
        g.change_controller(spell, permanent_by);
        g.add_effect(source, permanent, EffectKind::Control(spell_by), Duration::Indefinite);
    });
    true
}

/// "Those players exchange control of those [permanents]" (CR 701.12a-b) for several at once: every one of `from_a` goes to `b` and every one of
/// `from_b` to `a`, in one simultaneous event with no end. All or nothing: if one of them isn't on the battlefield under the
/// control of the player it is given by, or can't be controlled by the player it goes to (CR 101.2), nothing changes hands.
/// Whether it happened. Cultural Exchange prints it.
pub fn control_of_groups(g: &mut dyn Game, source: ObjectId, (a, from_a): (PlayerId, &[ObjectId]), (b, from_b): (PlayerId, &[ObjectId])) -> bool {
    let given: Vec<(ObjectId, PlayerId, PlayerId)> = from_a.iter().map(|&id| (id, a, b)).chain(from_b.iter().map(|&id| (id, b, a))).collect();
    if a == b || !given.iter().all(|&(id, from, to)| is_live(g, id) && g.is_on_battlefield(id) && g.controller(id) == from && !g.cant_gain_control(to, id)) {
        return false;
    }
    let _ = g.one_instruction(&mut |g| {
        g.settle_once(&mut |g| {
            for &(id, _, to) in &given {
                g.add_effect(source, id, EffectKind::Control(to), Duration::Indefinite);
            }
        });
        Ok(())
    });
    true
}

/// "Exchange control of [target A] and [target B]" (CR 701.12a-b) for a spell or ability whose targets 0 and 1 are the two
/// permanents: both must still be legal targets as it resolves, or the exchange can't be completed and none of it happens; two
/// permanents one player controls exchange nothing. Auras and Equipment attached to them stay with their controllers.
/// Switcheroo, Oko, Thief of Crowns, Bilbo's Burglar's Plot and Trade the Helm print it.
pub fn control_of_two_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let (Some(first), Some(second)) = (crate::targets::object(g, item, 0), crate::targets::object(g, item, 1)) {
        g.exchange_control(item.object, first, second);
    }
    Ok(())
}

/// "Exchange your hand and graveyard" (Harness Infinity) and "exchange your graveyard and library" (Morality Shift): the cards of two
/// zones of `player` - hand, graveyard or library - trade places at once (CR 701.12d), and an empty zone's exchange is still one
/// (CR 701.12f). Only cards trade: a token that left the battlefield for one of the zones is none (CR 111.7). No card is discarded
/// (CR 701.9a) or drawn. The owner arranges the cards that arrive in a graveyard as the move itself has it (CR 404.3).
pub fn zones(g: &mut dyn Game, player: PlayerId, a: ZoneKind, b: ZoneKind) {
    let (a, b) = (Zone::new(a, player), Zone::new(b, player));
    let mut moves = Vec::new();
    for (from, to) in [(a, b), (b, a)] {
        moves.extend(g.state().zone(from).iter().filter(|&&id| g.obj(id).is_card()).map(|&card| (card, to)));
    }
    g.move_together(&moves, MoveReason::Other);
}

/// `a` and `b` exchange powers for `duration`, by `source`'s ability (CR 701.12a, 701.12g): the power each has now is set for the other
/// (layer 7b, CR 613.4b), by one effect, so what modifies a power goes on applying to the one it was given. If either has left the
/// battlefield, phased out (CR 702.26b) or has no power (a noncreature permanent, CR 208.3), no part of the exchange happens.
/// Whether it did. Serene Master prints it.
pub fn powers(g: &mut dyn Game, source: ObjectId, a: ObjectId, b: ObjectId, duration: Duration) -> bool {
    if !g.is_on_battlefield(a) || !g.is_on_battlefield(b) {
        return false;
    }
    let (Some(power_a), Some(power_b)) = (g.chars(a).power, g.chars(b).power) else { return false };
    instruction(g, |g| {
        g.add_effect(source, a, EffectKind::SetPower(power_b), duration);
        g.add_effect(source, b, EffectKind::SetPower(power_a), duration);
    });
    true
}
