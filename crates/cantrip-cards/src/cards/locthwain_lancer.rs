use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "each opponent loses 1 life and you draw a card" (CR 119.3, 121.1): the life loss is one event for each opponent, then the draw.
fn each_opponent_loses_1_life_and_you_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_1_life(g, item)?;
    effects::draw_a_card(g, item)?;
    Ok(())
}

/// "Whenever a nontoken Knight you control dies" (CR 603.10a, 700.4): any such permanent, as it last was on the battlefield. The Lancer
/// itself counts as any other does, only while it is a Knight and no token.
fn a_nontoken_knight_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, id| {
        !q.obj(id).token && q.chars(id).has_subtype(q.words(me.source).subtype(Subtype::Knight))
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_nontoken_knight_you_control_dies),
        each_opponent_loses_1_life_and_you_draw_a_card,
        "Whenever a nontoken Knight you control dies, each opponent loses 1 life and you draw a card.",
    )],
    ..oracle::LOCTHWAIN_LANCER
};
