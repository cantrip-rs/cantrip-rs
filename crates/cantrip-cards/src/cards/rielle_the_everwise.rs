use cantrip_api::*;
use cantrip_mechanics::{history, statics, triggers};
use cantrip_oracle as oracle;

/// "Rielle gets +1/+0 for each instant and sorcery card in your graveyard" (CR 613.4c, layer 7c): counted whenever the
/// layer is, so a card that goes to the graveyard counts at once.
fn power_per_instant_and_sorcery_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = statics::instant_and_sorcery_cards_in_your_graveyard(q, source) as i32;
    chars.power = chars.power.map(|v| v + n);
}

/// "Whenever you discard one or more cards for the first time each turn" (CR 603.2, 701.9a): you discarded, and nothing before it this
/// turn. The history ends just before the events of the time being judged, so each card of the first discard finds none.
fn you_discard_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_discard(q, me, event).filter(|_| history::cards_discarded_this_turn(q, me.controller) == 0)
}

/// "Whenever you discard one or more cards for the first time each turn, draw that many cards" (CR 603.2, 121.1): the batch
/// the discard made is the count, the same as Marauding Mako's counters.
fn draw_that_many_discarded(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = g.event_objects(item).len() as u32;
    g.draw(item.controller, many);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DISCARDED, you_discard_for_the_first_time_each_turn).for_the_first_time(),
        draw_that_many_discarded,
        "Whenever you discard one or more cards for the first time each turn, draw that many cards.",
    )
    .once_per_batch()],
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        power_per_instant_and_sorcery_in_your_graveyard,
        "Rielle gets +1/+0 for each instant and sorcery card in your graveyard.",
    )],
    ..oracle::RIELLE_THE_EVERWISE
};
