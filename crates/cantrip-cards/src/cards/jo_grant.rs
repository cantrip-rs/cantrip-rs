use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Each historic card in your hand" (CR 700.6, 108.2): a legendary card, an artifact card or a Saga card, a land among them, in
/// the hand of the player who controls Jo.
fn historic_card_in_your_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::hand(q.controller(source)) && triggers::is_historic_chars(so_far)
}

/// "Whenever you cycle a card" (CR 702.29c): any card, whatever gave it cycling, by this ability's controller.
fn you_cycle_a_card(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Cycled { player, .. } if player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::CYCLED, you_cycle_a_card),
        effects::plus_one_counter_on_this,
        "Whenever you cycle a card, put a +1/+1 counter on Jo Grant.",
    )],
    delayed: &[triggers::cycling(mana("{2}{W}"), "Cycling {2}{W}")],
    statics: &[static_ability(
        Layer::Ability,
        historic_card_in_your_hand,
        statics::grant_delayed_ability,
        "Each historic card in your hand has cycling {2}{W}.",
    )
    .everywhere()],
    ..oracle::JO_GRANT
};
