use cantrip_api::*;
use cantrip_mechanics::delayed::return_subject_to_hand;
use cantrip_oracle as oracle;

/// "Whenever a permanent deals damage to you" (CR 120.3, 603.2): one trigger for each permanent that deals damage to the ability's
/// controller, combat or not and whoever controls it, with that permanent as the trigger's subject. One sacrificed for the damage
/// deals it as the permanent it last was (CR 608.2h): a departed object keeps the zone it left from. A spell, or a card elsewhere, is
/// not a permanent (CR 110.1), and zero damage is not dealt at all (CR 120.8).
fn a_permanent_deals_damage_to_you(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(player), .. }
            if *player == asker.controller && q.obj(*source).zone.is(ZoneKind::Battlefield) =>
        {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_permanent_deals_damage_to_you),
        return_subject_to_hand,
        "Whenever a permanent deals damage to you, return it to its owner's hand.",
    )],
    ..oracle::DISSIPATION_FIELD
};
