use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards};
use cantrip_oracle as oracle;

/// "This creature enters with a number of +1/+1 counters on it equal to the number of land cards in all graveyards" (CR 614.1c,
/// 122.1): a replacement effect, so the count is taken as it enters, from every player's graveyard (CR 404.1).
fn enters_with_a_counter_per_land_card_in_graveyards(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let lands = graveyards::cards_in_graveyards(g.state())
        .filter(|&id| g.chars(id).is(CardType::Land))
        .count();
    entering.counters[CounterKind::PlusOne as usize] += lands as i32;
    Ok(())
}

/// "Whenever a land card is put into a graveyard from anywhere" (CR 603.6): any player's land card, a card that is a land card in the
/// graveyard it reached (CR 400.7), from any zone; a token or a copy is no card (CR 108.2, 111.1).
fn a_land_card_is_put_into_a_graveyard(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Graveyard) && !q.obj(*new).token && !q.obj(*new).card_copy && q.chars(*new).is(CardType::Land) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_per_land_card_in_graveyards),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_land_card_is_put_into_a_graveyard),
        |g, item| effects::may_pay_to_return_this_to_hand(g, item, cost("{G}{G}")),
        "Whenever a land card is put into a graveyard from anywhere, you may pay {G}{G}. If you do, return this card from your graveyard to your hand.",
    )
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::CENTAUR_VINECRASHER
};
