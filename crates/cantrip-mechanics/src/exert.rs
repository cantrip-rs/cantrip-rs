//! Exert as a creature attacks (CR 701.43d): "You may exert this creature as it attacks. When you do, ..." - an optional
//! cost to attack (CR 508.1g) and the triggered ability linked to it (CR 607.2h). Glorybringer, Ahn-Crop Crasher and Tah-Crop
//! Elite print it. An exerted permanent won't untap during its controller's next untap step (CR 701.43a); the core exerts
//! it as the cost is paid and owns the trigger (`TriggeredDef::attack_option`). Exerting as a cost of an activated ability
//! (Arena of Glory) is `cantrip_api::EXERT`.

use cantrip_api::*;

/// "You may exert this creature as it attacks. When you do, `effect`": `text` is the paragraph as printed. The ability's
/// targets, if any, are chosen as it is put on the stack, after the attackers are declared; with none legal it is removed
/// from the stack, and exerting was still allowed (Glorybringer's ruling, CR 603.3d).
///
/// A condition on the exert itself uses `.attack_condition(..)` (CR 508.1g), distinct from the linked
/// trigger's intervening `.condition(..)` (CR 603.4). Combat Celebrant asks its own history predicate.
pub const fn as_it_attacks(effect: Effect, text: &'static str) -> AbilityDef {
    paid_as_it_attacks(AttackOption::Exert, effect, text)
}

/// "You may exert this creature as it attacks", with no "when you do" of its own (CR 508.1g, 701.43d): the exert is offered as
/// the creature is declared as an attacker, and nothing is put on the stack for it. What it is worth is another ability of the
/// card, such as `triggers::YOU_EXERT_A_CREATURE`, or nothing. Battlefield Scavenger, Trueheart Twins and Resolute Survivors
/// print it.
pub const fn may_exert_as_it_attacks(text: &'static str) -> AbilityDef {
    // The offer lives on a trigger linked to it. This one's condition never holds, so it never triggers (CR 603.4).
    as_it_attacks(nothing, text).condition(never)
}

fn nothing(_: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

fn never(_: &dyn Query, _: &Asker) -> bool {
    false
}
