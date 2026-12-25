use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::prevention::attacking_creature_you_control;
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt to attacking artifact creatures you control" (CR 615.1, 510.2): combat damage dealt
/// to an attacking artifact creature that the controller of Losheel controls, tokens included.
fn combat_damage_to_attacking_artifact_creature(q: &dyn Query, asker: &Asker, e: &DamageEvent) -> bool {
    e.combat && matches!(e.target, Target::Object(o) if attacking_creature_you_control(q, asker, o) && q.chars(o).is(CardType::Artifact))
}

/// "Whenever one or more artifact creatures you control enter" (CR 603.2c, 603.6a): an artifact creature, a token included, that
/// enters under the control of the ability's controller; those that enter together are one event.
fn artifact_creatures_enter(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.chars(*new).is(CardType::Artifact)
                && q.chars(*new).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, artifact_creatures_enter),
        |g, item| effects::draw(g, item, 1),
        "Whenever one or more artifact creatures you control enter, draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)
    .once_per_batch()],
    preventions: &[PreventionDef {
        hint: "prevents all combat damage dealt to attacking artifact creatures you control",
        applies: combat_damage_to_attacking_artifact_creature,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::LOSHEEL_CLOCKWORK_SCHOLAR
};
