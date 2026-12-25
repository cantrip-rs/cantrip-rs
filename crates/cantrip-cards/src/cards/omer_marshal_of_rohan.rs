use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more other attacking legendary creatures you control die" (CR 603.2c, 603.10a, 700.4): asked of each creature
/// that dies but Éomer itself, as it last was on the battlefield: attacking, legendary and under its controller's control.
fn another_attacking_legendary_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if *old != me.source && q.was_attacking(*old) && q.chars(*old).supertypes.legendary => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_attacking_legendary_creature_you_control_dies),
        effects::untap_your_creatures_and_add_a_combat_phase,
        "Whenever one or more other attacking legendary creatures you control die, untap all creatures you control. After this phase, there is an additional combat phase. This ability triggers only once each turn.",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::OMER_MARSHAL_OF_ROHAN
};
