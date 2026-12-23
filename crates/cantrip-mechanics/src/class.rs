//! Class levels (CR 717): "{cost}: Level N" is an activated ability, activated only as a sorcery and only while the Class
//! is level N-1 (CR 717.2a); when it resolves the Class becomes level N (CR 717.2a). The level is a designation, never a
//! counter (CR 717.2b, 717.4), and a permanent that has none is treated as level 1 (CR 717.2d). Does Machines,
//! Innkeeper's Talent, Stormchaser's Talent and Caretaker's Talent print it.

use cantrip_api::*;

/// The level a Class is at: 1 until a level ability has resolved (CR 717.2d).
pub fn level(q: &dyn Query, source: ObjectId) -> u8 {
    q.obj(source).class_level.max(1)
}

/// "As long as this Class is level `n` or greater" (CR 717.2a), asked by a static ability's layer predicate, which has the game
/// state and not the finished characteristics: `level_at_least` for every other ability. Alchemist's Talent gives its level 2
/// static so.
pub fn at_least(state: &GameState, source: ObjectId, n: u8) -> bool {
    state.obj(source).class_level.max(1) >= n
}

/// "Creatures you control ..." the ability a Class has at level `N` (CR 717.2a), as a static ability's layer predicate:
/// `statics::your_creatures`, and nothing below the bar. Paladin Class, Rogue Class, Sorcerer Class (level 2) and Barbarian Class
/// (level 3) print it.
pub fn your_creatures_at_level<const N: u8>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    at_least(q.state(), source, N) && crate::statics::your_creatures(q, source, affected, so_far)
}

/// "As long as this Class is level `N` or greater, it has [ability]" (CR 717.2a) as a `Condition`: a triggered ability below the
/// bar does not exist until the level is reached, so it goes on the ability with `AbilityDef::only_if` (it decides whether it
/// triggers and is not asked again as it resolves, unlike an intervening "if"), and a play permission below the bar is in a
/// `PlayRule::While`. A Class keeps what an earlier level gave it, so the question is never "is level N". Warlock Class,
/// Artificer Class and Ranger Class ask it.
pub fn level_at_least<const N: u8>(q: &dyn Query, asker: &Asker) -> bool {
    at_least(q.state(), asker.source, N)
}

/// "Spells you cast from anywhere other than your hand cost {2} less to cast", the ability a Class has at level 3 (CR 717.2a,
/// 601.2f): `cost_reduction::spells_you_cast_from_outside_your_hand_cost_less`, and nothing below the bar. Fortune Teller's
/// Talent and Advanced Reconstruction print it.
pub fn spells_from_outside_your_hand_cost_two_less_at_level_three(
    q: &dyn Query,
    source: ObjectId,
    player: PlayerId,
    costed: Costed,
    targets: &[Target],
) -> CostDelta {
    if !at_least(q.state(), source, 3) {
        return CostDelta::NONE;
    }
    crate::cost_reduction::spells_you_cast_from_outside_your_hand_cost_less::<2>(q, source, player, costed, targets)
}

fn at_level_one(q: &dyn Query, asker: &Asker) -> bool {
    level(q, asker.source) == 1
}

fn at_level_two(q: &dyn Query, asker: &Asker) -> bool {
    level(q, asker.source) == 2
}

fn become_level_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.set_class_level(item.object, 2);
    Ok(())
}

fn become_level_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.set_class_level(item.object, 3);
    Ok(())
}

/// "{cost}: Level 2" (CR 717.2a): only as a sorcery, only while the Class is level 1.
pub const fn level_two(mana: &str, text: &'static str) -> AbilityDef {
    ability(cost(mana), become_level_two, text).class_level().sorcery_speed().condition(at_level_one)
}

/// "{cost}: Level 3" (CR 717.2a): only as a sorcery, only while the Class is level 2.
pub const fn level_three(mana: &str, text: &'static str) -> AbilityDef {
    ability(cost(mana), become_level_three, text).class_level().sorcery_speed().condition(at_level_two)
}

fn became_level_two(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ClassLevel { object, level: 2 } if *object == source => Fired::PLAIN,
        _ => None,
    }
}

/// "When this Class becomes level 2" (CR 717.2a, 603.2e).
pub const BECOMES_LEVEL_TWO: Trigger = when(EventMask::CLASS_LEVEL, became_level_two);

fn became_level_three(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ClassLevel { object, level: 3 } if *object == source => Fired::PLAIN,
        _ => None,
    }
}

/// "When this Class becomes level 3" (CR 717.2a, 603.2e). Cool but Rude and Builder's Talent print it.
pub const BECOMES_LEVEL_THREE: Trigger = when(EventMask::CLASS_LEVEL, became_level_three);
