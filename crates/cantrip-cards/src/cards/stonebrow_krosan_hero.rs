use cantrip_api::*;
use cantrip_mechanics::triggers::subject_gets;
use cantrip_oracle as oracle;

/// "Whenever a creature you control with trample attacks" (CR 508.3a, 603.2c, 702.19): each creature of its controller's with trample
/// as it is declared an attacker; the ability is about that attacker.
fn creature_you_control_with_trample_attacks(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == asker.controller && q.chars(*attacker).has(Keyword::Trample) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creature_you_control_with_trample_attacks),
        subject_gets::<2, 2>,
        "Whenever a creature you control with trample attacks, it gets +2/+2 until end of turn.",
    )],
    ..oracle::STONEBROW_KROSAN_HERO
};
