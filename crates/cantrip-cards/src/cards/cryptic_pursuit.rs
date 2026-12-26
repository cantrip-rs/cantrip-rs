use cantrip_api::*;
use cantrip_mechanics::{manifest, triggers};
use cantrip_oracle as oracle;

/// "Exile it if it's an instant or sorcery card. You may cast that card until the end of your next turn" (CR 608.2c, 400.7, 118.9):
/// the card the creature became in the graveyard, which its last controller casts from exile whoever owns it. One that has left
/// the graveyard since is another object, and stays where it is.
fn exile_it_if_an_instant_or_sorcery_then_you_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    let cards: Vec<ObjectId> = g
        .found_all_after_move(died)
        .into_iter()
        .filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard) && (g.chars(card).is(CardType::Instant) || g.chars(card).is(CardType::Sorcery)))
        .collect();
    let exiled = g.exile_all(&cards);
    g.end_sentence();
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, item.controller, PlayGrant { expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_from_your_hand),
            manifest::controller_manifests,
            "Whenever you cast an instant or sorcery spell from your hand, manifest the top card of your library.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::face_down_creature_you_control_dies),
            exile_it_if_an_instant_or_sorcery_then_you_may_cast_it,
            "Whenever a face-down creature you control dies, exile it if it's an instant or sorcery card. You may cast that card until the end of your next turn.",
        ),
    ],
    ..oracle::CRYPTIC_PURSUIT
};
