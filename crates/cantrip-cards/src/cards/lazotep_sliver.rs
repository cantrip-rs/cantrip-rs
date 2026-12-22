use cantrip_api::*;
use cantrip_mechanics::{afflict, amass, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken Sliver you control dies" (CR 700.4, 603.10a, 111.7): a Sliver that was not a token as it last was on the
/// battlefield, this creature too, if it is one.
fn nontoken_sliver_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).token => None,
        _ => triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Sliver) }>(q, me, event),
    }
}

/// "Sliver creatures you control have afflict 2." (CR 613.1f, 702.130) and "Whenever a nontoken Sliver you control dies, amass Slivers 2."
/// (CR 701.47, 603.10a): this creature's own death too, if it is a Sliver.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, nontoken_sliver_you_control_dies),
        amass::amass_slivers::<2>,
        "Whenever a nontoken Sliver you control dies, amass Slivers 2.",
    )],
    delayed: &[afflict::trigger::<2>("Afflict 2")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have afflict 2.",
    )],
    ..oracle::LAZOTEP_SLIVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SLIVER_ARMY];
