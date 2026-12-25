use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever another creature you control attacks, it gains trample and indestructible until end of turn" (CR 508.1m,
/// 702.19a, 702.12b, 611.2a): the attacker the trigger is about, when it is not this creature. Its own attack does not count,
/// so the Chieftain's own printed trample and indestructible are not what it hands out.
fn another_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker != me.source && q.controller(*attacker) == me.controller => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, another_creature_you_control_attacks),
        effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample, Keyword::Indestructible]).0 }>,
        "Whenever another creature you control attacks, it gains trample and indestructible until end of turn.",
    )],
    ..oracle::STONEHOOF_CHIEFTAIN
};
