use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a land an opponent controls enters" (CR 603.6a): a land entering the battlefield under an opponent's control (as
/// it entered). The trigger is about that opponent (`Fired::about`'s player subject), the player who loses the life.
fn opponents_land_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) != me.controller && q.chars(*new).is(CardType::Land) =>
        {
            Fired::about(Target::Player(q.controller(*new)))
        }
        _ => None,
    }
}

/// "Whenever a land an opponent controls enters, that player loses 2 life and you gain 2 life" (CR 119.3): the shared
/// `effects::that_player_loses_life_you_gain_life` of 2.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, opponents_land_enters),
        effects::that_player_loses_life_you_gain_life::<2>,
        "Whenever a land an opponent controls enters, that player loses 2 life and you gain 2 life.",
    )],
    ..oracle::POLLUTED_BONDS
};
