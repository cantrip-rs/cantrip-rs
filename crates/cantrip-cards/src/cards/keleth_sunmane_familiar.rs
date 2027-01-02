use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a commander you control attacks" (CR 508.1m, 903.3): whoever owns it; the commander is the subject.
fn a_commander_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && q.obj(*attacker).commander => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_commander_you_control_attacks),
        effects::plus_one_counter_on_that_permanent,
        "Whenever a commander you control attacks, put a +1/+1 counter on it.",
    )],
    ..oracle::KELETH_SUNMANE_FAMILIAR
};
