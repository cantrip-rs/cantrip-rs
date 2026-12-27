use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever a green creature you control enters" (CR 603.6a): a creature you control enters (the trigger's subject is that
/// creature), green as it enters, the color word read through this enchantment's text (CR 612.2).
fn green_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, .. } if q.chars(*new).colors.has(q.words(me.source).color(Color::Green)) => triggers::creature_you_control_enters(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::colored_creatures_you_control::<{ Color::Green as u8 }>,
        statics::plus_pt::<1, 1>,
        "Green creatures you control get +1/+1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, green_creature_you_control_enters),
        effects::scry_one,
        "Whenever a green creature you control enters, scry 1.",
    )],
    ..oracle::SYLVAN_ANTHEM
};
