use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control dies" (CR 700.4, 603.10a), about that creature: one under your control as it last was on the
/// battlefield, whoever owns it.
fn creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| q.chars(old).is(CardType::Creature))?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_you_control_dies),
        effects::gain_life_equal_to_subject_toughness,
        "Whenever a creature you control dies, you gain life equal to that creature's toughness.",
    )],
    ..oracle::PROPER_BURIAL
};
