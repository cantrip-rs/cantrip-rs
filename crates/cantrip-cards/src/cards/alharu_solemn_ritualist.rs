use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature you control with a +1/+1 counter on it dies" (CR 700.4, 603.10a, 111.7): a creature you controlled as
/// it died, not a token, with a +1/+1 counter on it as it last was on the battlefield. Alharu itself counts if it had one.
fn nontoken_creature_you_control_with_a_plus_one_counter_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).token => None,
        _ => triggers::creature_you_control_with_a_plus_one_counter_dies(q, me, event),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::plus_one_counter_on_each_target,
            "When Alharu enters, put a +1/+1 counter on each of up to two other target creatures.",
        )
        .targets(&[targets::OTHER_CREATURE.between(0, 2)]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, nontoken_creature_you_control_with_a_plus_one_counter_dies),
            tokens::create_a_white_flying_spirit,
            "Whenever a nontoken creature you control with a +1/+1 counter on it dies, create a 1/1 white Spirit creature token with flying.",
        ),
    ],
    ..oracle::ALHARU_SOLEMN_RITUALIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
