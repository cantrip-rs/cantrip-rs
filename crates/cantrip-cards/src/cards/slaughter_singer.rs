use cantrip_api::*;
use cantrip_mechanics::triggers::subject_gets;
use cantrip_oracle as oracle;

/// "Whenever another creature you control with toxic attacks" (CR 508.3a, 702.164b): each creature of its controller's declared as
/// an attacker, other than this one, that has toxic as it is declared; the ability is about that attacker.
fn another_toxic_creature_you_control_attacks(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker != asker.source && q.controller(*attacker) == asker.controller && q.chars(*attacker).toxic > 0 => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, another_toxic_creature_you_control_attacks),
        subject_gets::<1, 1>,
        "Whenever another creature you control with toxic attacks, it gets +1/+1 until end of turn.",
    )],
    ..oracle::SLAUGHTER_SINGER
};
