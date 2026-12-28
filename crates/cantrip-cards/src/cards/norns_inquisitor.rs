use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a permanent you control transforms into a Phyrexian" (CR 701.27a, 603.2): turned over, and the face it now shows
/// is a Phyrexian (the Incubator's 0/0 Phyrexian artifact creature). A permanent that converts transforms too (CR 701.27f, 701.28).
/// Only Norn's Inquisitor prints it.
fn yours_transforms_into_phyrexian(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (Event::Transformed { object } | Event::Converted { object }) = event else { return None };
    let phyrexian = q.words(me.source).subtype(Subtype::Phyrexian);
    if q.controller(*object) == me.controller && q.chars(*object).has_subtype(phyrexian) { Fired::about(Target::Object(*object)) } else { None }
}

/// The +1/+1 counter goes on the permanent that transformed (the subject of the trigger), not on this creature.
fn plus_one_counter_on_transformed_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(permanent) = item.subject else { return Ok(()) };
    effects::counters_on_each(g, &[permanent], CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::incubate_n::<2>, "When this creature enters, incubate 2."),
        triggered(
            when_asked(EventMask::TRANSFORMED, yours_transforms_into_phyrexian),
            plus_one_counter_on_transformed_permanent,
            "Whenever a permanent you control transforms into a Phyrexian, put a +1/+1 counter on it.",
        ),
    ],
    ..oracle::NORNS_INQUISITOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
