use cantrip_api::*;
use cantrip_mechanics::{effects, encore, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card in defending player's graveyard" (CR 115.1, 508.5): the defending player of the attacking creature (the
/// asker's source, the creature with this ability), still so once it has left the battlefield (`Query::defending_player`), and the
/// card is still that card (CR 400.7).
fn creature_card_in_defending_players_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    targets::card_in_graveyard(q, t, &[CardType::Creature]) && q.defending_player(asker.source) == Some(q.obj(id).zone.player)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::return_first_target_to_battlefield,
            "Whenever this creature attacks, put target creature card from defending player's graveyard onto the battlefield under your control.",
        )
        .targets(&[target(creature_card_in_defending_players_graveyard)]),
        encore::ability(
            mana("{6}{B}{B}"),
            "Encore {6}{B}{B} ({6}{B}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::RAKSHASA_DEBASER
};
