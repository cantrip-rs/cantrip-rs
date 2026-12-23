use cantrip_api::*;
use cantrip_mechanics::triggers::subject_gets;
use cantrip_oracle as oracle;

/// "Whenever another creature you control attacks" (CR 508.3a, 603.2c): each creature of its controller's declared as an attacker,
/// other than this one; the ability is about that attacker.
fn another_creature_you_control_attacks(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker != asker.source && q.controller(*attacker) == asker.controller => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, another_creature_you_control_attacks),
        subject_gets::<0, 1>,
        "Whenever another creature you control attacks, it gets +0/+1 until end of turn.",
    )],
    ..oracle::GLORY_BEARERS
};
