//! "Roll a d20" whose result is a number: read from a table with the same effect in every row (CR 706.3a), or carried by a "when you do".

use cantrip_api::*;

/// "Roll a d20. 1—9 | [this many]. 10—19 | [this many]. 20 | [this many]" (CR 706.3, 706.3a): the roll of the resolving item's
/// controller, and the number of the row its result falls in, `rows` in printed order. A result a modifier puts outside every
/// row gives none, 0. Chaos Channeler (cards exiled), Djinni Windseer (scry), Hoarding Ogre (Treasures), Swarming Goblins
/// (Goblins) and Sylvan Shepherd (life) print it.
pub fn roll_d20_for_a_number(g: &mut dyn Game, item: &StackItem, rows: [u32; 3]) -> u32 {
    match g.roll_die(item.controller, 20).result {
        1..=9 => rows[0],
        10..=19 => rows[1],
        20 => rows[2],
        _ => 0,
    }
}

/// "Roll a d20. When you do, ... X ..., where X is the result" (CR 706.2, 603.12): rolling is doing it, so the reflexive ability,
/// the card's first `delayed` one, triggers on every roll and carries the result, with any modifier applied, as its count; its
/// targets are chosen as it is put on the stack. X below 0, which only a modifier gives, is `BELOW_ZERO_IS_ZERO` where it is how much
/// the effect does (CR 107.1b: Ancient Bronze Dragon's counters). Where it is compared with, it stays below 0, and no card can be
/// chosen for the ability, which has nothing to do and is not put on the stack (Ancient Brass Dragon's total mana value).
pub fn roll_d20_then_when_you_do<const BELOW_ZERO_IS_ZERO: bool>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let result = g.roll_die(item.controller, 20).result;
    if let Ok(x) = u32::try_from(if BELOW_ZERO_IS_ZERO { result.max(0) } else { result }) {
        g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None, x);
    }
    Ok(())
}
