use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature you control with power equal to its toughness attacks" (CR 508.3a, 603.2): both as it is declared an
/// attacker.
fn symmetric_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller => {
            let creature = q.chars(*attacker);
            if creature.power == creature.toughness { Fired::about(Target::Object(*attacker)) } else { None }
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, symmetric_creature_you_control_attacks),
        effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>,
        "Whenever a creature you control with power equal to its toughness attacks, it gains trample until end of turn.",
    )],
    ..oracle::MASTER_SYMMETRIST
};
