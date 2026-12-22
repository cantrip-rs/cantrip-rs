use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever a Sliver deals combat damage to a creature" (CR 510.2, 603.2): the trigger is about the creature dealt the damage,
/// once for each such damage event, by any Sliver under either controller's control.
fn sliver_dealt_combat_damage_to_a_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Object(id), kind, .. }
            if kind.is_combat() && kind.dealt_to_creature() && q.chars(*from).has_subtype(q.words(source).subtype(Subtype::Sliver)) =>
        {
            Fired::about(Target::Object(*id))
        }
        _ => None,
    }
}

/// "Destroy that creature. It can't be regenerated." (CR 701.8, 701.19c): the trigger's subject, destroyed past any
/// regeneration shield; nothing if it has left the battlefield since (CR 400.7).
fn destroy_that_creature_no_regen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && targets::permanent(g, creature)
    {
        g.destroy_no_regen(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, sliver_dealt_combat_damage_to_a_creature),
        destroy_that_creature_no_regen,
        "Whenever a Sliver deals combat damage to a creature, destroy that creature. It can't be regenerated.",
    )],
    ..oracle::TOXIN_SLIVER
};
