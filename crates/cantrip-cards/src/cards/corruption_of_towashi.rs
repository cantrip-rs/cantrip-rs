use cantrip_api::*;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

const MAY_DRAW_ONCE_EACH_TURN: Question = Question::new("Draw", "draw a card?", "Only once each turn", "Draw", "Don't draw");

/// Whether an object on the battlefield is "transformed" as it stands (CR 712.11, the rulings): a transforming double-faced
/// permanent with its back face up. A modal double-faced card played as its back face is not one.
fn is_transformed(q: &dyn Query, id: ObjectId) -> bool {
    let obj = q.obj(id);
    let front = q.card(obj.card);
    obj.transformed && front.back.is_some_and(|back| !front.back_land && !back.has_cost)
}

/// "Whenever a permanent you control transforms or a permanent you control enters transformed" (CR 701.27a, 712.11): turned over in
/// either direction, or entering with its back face up. Not at all once its controller has chosen to draw with it this turn (CR
/// 603.2h). Only Corruption of Towashi prints it.
fn yours_transforms_or_enters_transformed(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let transformed = match event {
        Event::Transformed { object, .. } => *object,
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && is_transformed(q, *new) => *new,
        _ => return None,
    };
    if q.controller(transformed) == me.controller && !done_this_turn(q, me) { Fired::PLAIN } else { None }
}

/// "You may draw a card. Do this only once each turn" (CR 603.2h, 121.3). Choosing to draw is what is done once, by the ruling, so
/// it is used up even if a replacement (dredge) takes the draw, and not by a refusal. An instance that was already waiting when
/// another was accepted does nothing.
fn may_draw_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.history().done_by(item) && effects::may_draw(g, item.controller, item.object, 1, &MAY_DRAW_ONCE_EACH_TURN)? {
        g.note_done(item);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::incubate_n::<4>, "When this enchantment enters, incubate 4."),
        triggered(
            when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::TRANSFORMED.0), yours_transforms_or_enters_transformed),
            may_draw_once_each_turn,
            "Whenever a permanent you control transforms or a permanent you control enters transformed, you may draw a card. Do this only once each turn.",
        ),
    ],
    ..oracle::CORRUPTION_OF_TOWASHI
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
