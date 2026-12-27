//! Regeneration (CR 701.19).

use cantrip_api::*;

/// Regenerate a permanent (CR 701.19a): create its shield until end of turn if it is still the same permanent (CR 400.7).
/// Regeneration, The Brute, Golgari Grave-Troll, Welding Jar and Yavimaya Hollow use this keyword action.
pub fn permanent(g: &mut dyn Game, source: ObjectId, object: ObjectId) {
    if crate::targets::permanent(g, object) {
        g.add_effect(source, object, EffectKind::RegenerationShield, Duration::EndOfTurn);
    }
}

/// "Regenerate this creature" (CR 701.19a): the ability's source, if it remains the same permanent (CR 400.7).
/// Golgari Grave-Troll, River Boa and Drudge Skeletons print it.
pub fn this(g: &mut dyn Game, item: &StackItem) {
    permanent(g, item.object, item.object);
}

/// "Regenerate this creature" as a whole ability effect (CR 701.19a).
/// Scavenging Ghoul, Golgari Grave-Troll, Sedge Troll and Walking Dead print it.
pub fn this_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this(g, item);
    Ok(())
}

/// "Regenerate enchanted creature" and "Regenerate equipped creature" (CR 701.19a, 303.4m, 301.5): the creature the Aura or Equipment
/// is attached to when the ability resolves, or was as it left the battlefield (CR 608.2h). Regeneration, The Brute and Ring of
/// Xathrid print it.
pub fn enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to {
        permanent(g, item.object, creature);
    }
    Ok(())
}

/// "Regenerate each creature you control" as a whole effect (CR 701.19a): the creatures its controller controls as it resolves
/// each get a shield, together. Golgari Charm and Loxodon Hierarch print it.
pub fn each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<_> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            permanent(g, item.object, creature);
        }
    });
    Ok(())
}

/// "Regenerate target permanent" (CR 701.19a): if it is still a legal target. Welding Jar and Yavimaya Hollow print it.
pub fn target(g: &mut dyn Game, item: &StackItem, slot: usize) {
    if !g.target_legal(item, slot) {
        return;
    }
    if let Target::Object(object) = g.state().target(item, slot) {
        permanent(g, item.object, object);
    }
}

/// "Regenerate target [permanent]" as a whole ability effect (CR 701.19a): the first target. Death Ward, Ragnar, Crypt Sliver and
/// Poultice Sliver print it.
pub fn target_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target(g, item, 0);
    Ok(())
}

/// "Target creature can't be regenerated this turn" (CR 701.19c, 611.2a): the first target's regeneration shields are not
/// applied until end of turn. The abilities that make the shields can still be activated. Furnace Brood, Hurr Jackal and
/// Orcish Healer print it.
pub fn target_creature_cant_be_regenerated(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, target, EffectKind::CantBeRegenerated, Duration::EndOfTurn);
    });
    Ok(())
}
