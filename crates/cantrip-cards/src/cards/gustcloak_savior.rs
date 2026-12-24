use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes blocked" (CR 509.3c): once for each such attacker, however many creatures block it, about
/// that attacker; Gustcloak Savior is one of them.
fn creature_you_control_becomes_blocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameBlocked { attacker } if q.controller(*attacker) == me.controller => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_BLOCKED, creature_you_control_becomes_blocked),
        effects::you_may_untap_it_and_remove_it_from_combat,
        "Whenever a creature you control becomes blocked, you may untap that creature and remove it from combat.",
    )],
    ..oracle::GUSTCLOAK_SAVIOR
};
