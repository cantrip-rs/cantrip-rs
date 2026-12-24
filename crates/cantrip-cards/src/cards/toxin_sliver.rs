use cantrip_api::*;
use cantrip_mechanics::effects;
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

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, sliver_dealt_combat_damage_to_a_creature),
        effects::destroy_subject_no_regen,
        "Whenever a Sliver deals combat damage to a creature, destroy that creature. It can't be regenerated.",
    )],
    ..oracle::TOXIN_SLIVER
};
