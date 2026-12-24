//! Detain (CR 701.35), a keyword action: until the next turn of the controller of the spell or ability that detains it, a
//! permanent can't attack or block and its activated abilities can't be activated. Those are rules about the permanent, not
//! abilities it gains, so a detained permanent stays detained when it loses its abilities, changes its controller or its
//! types, and is free as a new object once it has left the battlefield (CR 400.7). The three are the core's `CantAttack`
//! (CR 508.1c), `CantBlock` (CR 509.1b) and `CantActivateAbilities` (CR 602.5), so a creature already attacking or blocking
//! goes on doing so (CR 506.4a), mana abilities are stopped with the others (CR 605.1a), and static and triggered abilities
//! are not.

use cantrip_api::*;

/// `item`'s controller detains `permanents` (CR 701.35a), all at once: until that player's next turn, whatever becomes of the
/// source - and until that turn would have begun, if they leave the game (CR 800.4m). Lavinia of the Tenth detains each of a
/// set of permanents.
pub fn detain(g: &mut dyn Game, item: &StackItem, permanents: &[ObjectId]) {
    let until = Duration::UntilNextTurnOf(item.controller);
    instruction(g, |g| {
        for &permanent in permanents {
            for kind in [EffectKind::CantAttack, EffectKind::CantBlock, EffectKind::CantActivateAbilities] {
                g.add_effect(item.object, permanent, kind, until);
            }
        }
    });
}

/// "Detain target [permanent]", "detain up to two target [permanents]" as a whole instruction: each target that is still legal
/// (CR 608.2b), and nothing with none. Lyev Decree, Azorius Justiciar and Martial Law print it, among others; Linvala, Shield of
/// Sea Gate says the same in the words of the rule.
pub fn detain_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let targets = crate::targets::legal_objects(g, item);
    detain(g, item, &targets);
    Ok(())
}
