use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a black card is put into an opponent's graveyard from anywhere, you may draw a card" (CR 603.2c, 121.3, 608.2d): a card
/// that arrives in an opponent's graveyard from any zone and is black there (CR 105.2), not a token, which goes to the
/// graveyard too but isn't a card (CR 111.6, 111.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, black_card_put_into_an_opponents_graveyard),
        effects::may_draw_a_card,
        "Whenever a black card is put into an opponent's graveyard from anywhere, you may draw a card.",
    )],
    ..oracle::COMPOST
};

fn black_card_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if q.state().opponents(me.controller).any(|o| *to == Zone::graveyard(o))
                && !q.obj(*new).token
                && q.chars(*new).colors.has(q.words(me.source).color(Color::Black)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}
