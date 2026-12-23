use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dies or a creature card is put into a graveyard from a library" (CR 603.2c, 700.4): one trigger condition of
/// two, once for each creature and each card.
///
/// - A creature dies: any player's, a token included, looked back on as it last was on the battlefield (CR 603.10a), so
///   Dreadhound's own death and the creatures that die together with it trigger it.
/// - A creature card is put into any player's graveyard from a library: a creature card in the graveyard it reached (CR 400.7), and
///   never a token or a copy, which are no cards (CR 108.2, 111.1).
fn a_creature_dies_or_a_creature_card_is_milled(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_dies(q, me.source, event).or_else(|| creature_card_put_into_a_graveyard_from_a_library(q, event))
}

fn creature_card_put_into_a_graveyard_from_a_library(q: &dyn Query, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Graveyard)
                && event.moved_from().is_some_and(|from| from.is(ZoneKind::Library))
                && !q.obj(*new).token
                && !q.obj(*new).card_copy
                && q.chars(*new).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_mill::<3>, "When this creature enters, mill three cards."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_creature_dies_or_a_creature_card_is_milled),
            effects::each_opponent_loses_1_life,
            "Whenever a creature dies or a creature card is put into a graveyard from a library, each opponent loses 1 life.",
        ),
    ],
    ..oracle::DREADHOUND
};
