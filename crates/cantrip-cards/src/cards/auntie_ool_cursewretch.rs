use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more -1/-1 counters are put on a creature" (CR 122.6, 603.2c): on anyone's creature, by anyone, entering
/// with them too; judged as the creature was as they were put on it. It is about that creature.
fn minus_one_counters_put_on_a_creature(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::CountersPut { object, kind: CounterKind::MinusOne, amount, types, .. } if amount > 0 && types.has(CardType::Creature) => {
            Fired::about(Target::Object(object))
        }
        _ => None,
    }
}

/// "... draw a card if you control that creature. If you don't control it, its controller loses 1 life." (CR 608.2h): read as the
/// ability resolves, as the creature last was if it has left.
fn draw_or_its_controller_loses_a_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let controller = g.controller(creature);
    if controller == item.controller {
        effects::draw(g, item, 1)?;
    } else {
        g.lose_life(controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward_blight::<2>("Ward—Blight 2."),
        triggered(
            when(EventMask::COUNTERS, minus_one_counters_put_on_a_creature),
            draw_or_its_controller_loses_a_life,
            "Whenever one or more -1/-1 counters are put on a creature, draw a card if you control that creature. If you don't control it, its controller loses 1 life.",
        )
        .sums_per_subject(),
    ],
    ..oracle::AUNTIE_OOL_CURSEWRETCH
};
