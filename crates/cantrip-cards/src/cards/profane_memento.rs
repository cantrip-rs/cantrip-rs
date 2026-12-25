use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature card is put into an opponent's graveyard from anywhere" (CR 603.2c): each card that is a creature there,
/// in the graveyard of any opponent of the ability's controller, from any zone. A token is not a card (CR 111.6) and does not
/// trigger it; a card put into your own graveyard does not either.
fn creature_card_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if !q.obj(*new).token
                && q.chars(*new).is(CardType::Creature)
                && q.state().opponents(me.controller).any(|opponent| *to == Zone::graveyard(opponent)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_card_put_into_an_opponents_graveyard),
        effects::gain_one_life,
        "Whenever a creature card is put into an opponent's graveyard from anywhere, you gain 1 life.",
    )],
    ..oracle::PROFANE_MEMENTO
};
