use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{5}{R}, Exile this card from your graveyard: Each player discards their hand, then draws seven cards." (CR 602.2, 118.3, 701.9):
/// the ability is activated from the graveyard, and exiling the card from there is part of its cost.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{R}").and(EXILE_THIS),
        effects::each_player_discards_hand_then_draws_seven,
        "{5}{R}, Exile this card from your graveyard: Each player discards their hand, then draws seven cards.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::RUNEHORN_HELLKITE
};
