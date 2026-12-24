use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 black Insect creature token (CR 111.4). Nest of Scarabs makes it.
pub static INSECT_BLACK: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    ..tokens::INSECT
};

/// "Whenever you put one or more -1/-1 counters on a creature" (CR 122.6, 603.2c): put by you, on anyone's creature, each creature its
/// own event, whatever put them there: an effect, a cost, damage from a source with wither or infect, or a creature entering with them.
/// It is judged as the creature was just after they were put (CR 603.10), so one they kill counts. "That many" is the number put,
/// `data[0]`.
fn you_put_minus_one_counters_on_a_creature(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::MinusOne, amount, by, types, .. }
            if *by == me.controller && types.has(CardType::Creature) =>
        {
            Some(Fired { subject: Target::Object(*object), data: [*amount as u32, object.0] })
        }
        _ => None,
    }
}

/// "Create that many 1/1 black Insect creature tokens." (CR 111.1)
fn create_that_many_insects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &INSECT_BLACK, item.data[0])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, you_put_minus_one_counters_on_a_creature),
        create_that_many_insects,
        "Whenever you put one or more -1/-1 counters on a creature, create that many 1/1 black Insect creature tokens.",
    )],
    ..oracle::NEST_OF_SCARABS
};

pub static EXTRA: &[&CardDef] = &[&INSECT_BLACK];
