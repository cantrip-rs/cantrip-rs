use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever an artifact is put into an opponent's graveyard from the battlefield, you may draw a card" (CR 603.2c, 121.3, 608.2d). An
/// artifact the opponent owns goes to its owner's graveyard, so a stolen one counts by that graveyard (CR 400.3), and a token
/// goes there too before it ceases to exist (CR 111.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, artifact_put_into_an_opponents_graveyard_from_the_battlefield),
        effects::may_draw_a_card,
        "Whenever an artifact is put into an opponent's graveyard from the battlefield, you may draw a card.",
    )],
    ..oracle::VIRIDIAN_REVEL
};

fn artifact_put_into_an_opponents_graveyard_from_the_battlefield(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && q.state().opponents(me.controller).any(|o| *to == Zone::graveyard(o))
                && q.chars(*old).is(CardType::Artifact) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}
