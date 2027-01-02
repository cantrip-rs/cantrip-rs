use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "you gain 2 life and you may draw a card" (CR 119.3, 121.1): the life first, then the optional draw. The controller decides the
/// draw; a card drawn from an empty library is the usual state-based loss, and the draw is not forced.
fn gain_2_life_and_may_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 2)?;
    if effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

/// "Whenever a spell or ability an opponent controls causes you to discard a card" (CR 701.9a, 609.1, 603.2): you discarded a card
/// by an effect of a spell or ability an opponent of yours controls. A discard paid as a cost, or the cleanup step's, has no effect
/// causing it, so it does not match. Each card of a discard is its own event (CR 701.9a).
fn an_opponent_makes_you_discard_a_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Discarded { player, .. } = event else { return None };
    if *player != me.controller {
        return None;
    }
    let by = q.effect_controller()?;
    if q.state().opponents(me.controller).any(|opponent| opponent == by) {
        Fired::PLAIN
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DISCARDED, an_opponent_makes_you_discard_a_card),
        gain_2_life_and_may_draw_a_card,
        "Whenever a spell or ability an opponent controls causes you to discard a card, you gain 2 life and you may draw a card.",
    )],
    ..oracle::SPIRITUAL_FOCUS
};
