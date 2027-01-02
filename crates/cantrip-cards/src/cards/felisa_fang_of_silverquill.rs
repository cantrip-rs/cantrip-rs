use cantrip_api::*;
use cantrip_mechanics::{mentor, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature you control dies, if it had counters on it" (CR 603.4, 603.6c, 603.10a): counters of any kind, as it last
/// was on the battlefield. That can't change afterwards, so the "if" is asked once.
fn nontoken_creature_with_counters_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::nontoken_creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).counters_in_all() > 0 => Fired::about(Target::Object(*old)),
        _ => None,
    }
}

/// "X is the number of counters it had on it" (CR 608.2h): of every kind together.
fn create_that_many_inklings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dead) = item.subject else { return Ok(()) };
    let x = g.obj(dead).counters_in_all() as u32;
    tokens::create_by_rule(g, item.controller, &tokens::INKLING_2_1, x, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, nontoken_creature_with_counters_dies),
            create_that_many_inklings,
            "Whenever a nontoken creature you control dies, if it had counters on it, create X tapped 2/1 white and black Inkling creature tokens with flying, where X is the number of counters it had on it.",
        ),
    ],
    ..oracle::FELISA_FANG_OF_SILVERQUILL
};

pub static EXTRA: &[&CardDef] = &[&tokens::INKLING_2_1];
