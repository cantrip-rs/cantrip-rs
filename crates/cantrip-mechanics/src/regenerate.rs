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

/// "If this creature would be destroyed, regenerate it" (CR 701.19b), a static ability's: this permanent's own destruction, which
/// is none any more once another effect has sent it elsewhere than its owner's graveyard (CR 701.8a, 614.6: Rest in Peace). A
/// permanent that can't be regenerated is destroyed all the same (CR 701.19c, the core's to say). Clergy of the Holy Nimbus and
/// Mossbridge Troll print it.
pub const THIS_IF_IT_WOULD_BE_DESTROYED: ReplacementDef = replacement(
    ReplacementKind::ZoneChange,
    this_would_be_destroyed,
    regenerate_it_instead,
    "If this creature would be destroyed, regenerate it.",
);

fn this_would_be_destroyed(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    affected_would_be_destroyed(q, asker, asker.source, proposal)
}

fn regenerate_it_instead(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.regenerated = true;
    }
}

/// A regeneration shield (CR 701.19a) of a card that does more "if it regenerates this way": `then` is that, done as this very
/// shield is used, and never as another saves the permanent (CR 701.19a: each shield is an effect of its own). It is one of the
/// card's `granted_replacements`, made by `with_more` or, about a target, `replacements::make_replacement_about_target_this_turn`; `text` is the card's sentences as printed. Where two shields could apply,
/// the permanent's controller says which does (CR 616.1). Debt of Loyalty, Matopi Golem, Skeleton Scavengers and Soldevi Sentry
/// print one.
pub const fn shield_with_more(then: GrantedThen, text: &'static str) -> GrantedReplacementDef {
    granted_replacement(ReplacementKind::ZoneChange, affected_would_be_destroyed, regenerate_affected_instead, text).once().then(then).text(text)
}

fn affected_would_be_destroyed(q: &dyn Query, _: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.destruction() && z.object == affected && z.to == Zone::graveyard(q.obj(affected).owner))
}

fn regenerate_affected_instead(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.regenerated = true;
    }
}

/// Regenerates `object`, if it is still the same permanent (CR 400.7), by the resolving card's own `shield_with_more` (its first
/// granted replacement), until end of turn. `value` is what the shield keeps for its `then` (`Query::replacement_value`); 0 for none.
/// Matopi Golem, Skeleton Scavengers and Soldevi Sentry use it.
pub fn with_more(g: &mut dyn Game, item: &StackItem, object: ObjectId, value: u32) {
    if crate::targets::permanent(g, object) {
        let kind = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value };
        g.add_effect(item.object, object, kind, Duration::EndOfTurn);
    }
}

/// "Regenerate this creature. When it regenerates this way, ..." as a whole effect (CR 701.19a, 603.7a): this shield's own trigger
/// is `when_it_regenerates_this_way`. Matopi Golem and Skeleton Scavengers print it.
pub fn this_with_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    with_more(g, item, item.object, 0);
    Ok(())
}

/// "When it regenerates this way, ..." (CR 603.7a), from the `then` of `shield_with_more`: the first `delayed` ability of `card`
/// triggers once, for the player whose ability made the shield, about `subject`. Matopi Golem, Skeleton Scavengers and Soldevi
/// Sentry use it.
pub fn when_it_regenerates_this_way(g: &mut dyn Game, asker: &Asker, card: &'static CardDef, subject: Target) -> Vec<Together> {
    let card = g.card_id(card);
    g.reflexive_trigger(asker.source, asker.controller, AbilityRef::delayed(card, 0), subject);
    Vec::new()
}
