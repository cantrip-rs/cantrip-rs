use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_have_threshold};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(TAP).and(exile_from_graveyard(2)),
        effects::target_player_discards::<1>,
        "Threshold \u{2014} {1}{B}, {T}, Exile two cards from your graveyard: Target player discards a card. Activate only as a sorcery and only if there are seven or more cards in your graveyard.",
    )
    .targets(&[targets::PLAYER])
    .condition(you_have_threshold)
    .sorcery_speed()],
    ..oracle::CABAL_INQUISITOR
};
