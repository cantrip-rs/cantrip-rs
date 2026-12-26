use cantrip_api::*;
use cantrip_mechanics::{delayed, library};
use cantrip_oracle as oracle;

/// "Exile the top three cards of your library face down. You may look at those cards for as long as they remain exiled. Until your next
/// turn, you may play those cards" (CR 406.3, 601.3): a land among them under the ordinary land-play rules (CR 305.1). The delayed
/// ability is about the three cards (CR 603.7c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let grant = PlayGrant { lands: true, expiry: Expiry::UntilNextTurnOf(you), ..PlayGrant::CAST };
    let exiled = library::exile_top_face_down_may_look_and_play(g, you, 3, you, grant);
    delayed::at_your_next_upkeep_about(g, item, 0, &exiled);
    Ok(())
}

/// Those not played are the ones still exiled: a card played is a new object (CR 400.7).
fn put_the_rest_into_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::still_exiled(g, g.event_objects(item));
    g.put_into_graveyard(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    delayed: &[delayed_trigger(
        put_the_rest_into_your_graveyard,
        "At the beginning of your next upkeep, put any of those cards you didn't play into your graveyard.",
    )],
    ..oracle::THREE_WISHES
};
