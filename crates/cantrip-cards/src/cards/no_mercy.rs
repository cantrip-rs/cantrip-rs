use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature deals damage to you" (CR 120.3, 603.2): one trigger for each source that deals damage to the
/// ability's controller, of any kind (combat or not) and whoever controls it, with that creature as the trigger's subject.
/// A source that is not a creature is no trigger, and zero damage is not dealt at all (CR 120.8).
fn when_creature_deals_damage_to_you(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, target: Target::Player(p), .. } = event else { return None };
    if *p == asker.controller && q.chars(*source).is(CardType::Creature) {
        return Fired::about(Target::Object(*source));
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, when_creature_deals_damage_to_you),
        effects::destroy_subject,
        "Whenever a creature deals damage to you, destroy it.",
    )],
    ..oracle::NO_MERCY
};
