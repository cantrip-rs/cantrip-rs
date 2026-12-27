use cantrip_api::*;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

const MAY_DRAW_ONCE_EACH_TURN: Question = Question::new("Draw", "draw a card?", "Only once each turn", "Draw", "Don't draw");

/// "Whenever a permanent you control transforms or a permanent you control enters transformed" (CR 701.27a, 701.27h): turned over in
/// either direction, or a double-faced permanent entering with its back face up, a modal one played as that face included (CR
/// 712.9). The card's 2023-04-14 ruling, that modal ones can't enter transformed, is of the rules before they could transform (the
/// 2025-09-19 rulings: "a change from previous rules"). Converting counts (the Transformers' 2022-10-14 rulings: an ability that
/// triggers whenever a permanent transforms also triggers whenever one converts). Not at all once its controller has chosen to draw with it this turn (CR
/// 603.2h). Only Corruption of Towashi prints it.
fn yours_transforms_or_enters_transformed(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let transformed = match event {
        Event::Transformed { object, .. } | Event::Converted { object } => *object,
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.obj(*new).transformed => *new,
        _ => return None,
    };
    if q.controller(transformed) == me.controller && !done_this_turn(q, me) { Fired::PLAIN } else { None }
}

/// "You may draw a card. Do this only once each turn" (CR 603.2h, 121.3). Choosing to draw is what is done once, by the ruling, so
/// it is used up before the draw, even if a replacement (dredge, Out of the Tombs) takes it, and not by a refusal. An instance that was already waiting when
/// another was accepted does nothing.
fn may_draw_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.history().done_by(item) && effects::ask_may_draw(g, item.controller, item.object, 1, &MAY_DRAW_ONCE_EACH_TURN)? {
        g.note_done(item);
        g.draw(item.controller, 1);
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
