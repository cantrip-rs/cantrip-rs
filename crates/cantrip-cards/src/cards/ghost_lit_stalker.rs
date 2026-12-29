use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{4}{B}, {T}: Target player discards two cards. Activate only as a sorcery." (CR 701.9a, 602.5d): the tap ability is an
/// activated ability of the battlefield creature. "Channel — {5}{B}{B}, Discard this card: Target player discards four cards.
/// Activate only as a sorcery." (CR 602.1, 602.5d): the channel is an activated ability from the hand, sorcery speed only.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{4}{B}").and(TAP), effects::target_player_discards::<2>, "{4}{B}, {T}: Target player discards two cards. Activate only as a sorcery.")
            .targets(&[targets::PLAYER])
            .sorcery_speed(),
        ability(cost("{5}{B}{B}").and(DISCARD_THIS), effects::target_player_discards::<4>, "Channel \u{2014} {5}{B}{B}, Discard this card: Target player discards four cards. Activate only as a sorcery.")
            .targets(&[targets::PLAYER])
            .sorcery_speed()
            .from(ZoneKind::Hand),
    ],
    ..oracle::GHOST_LIT_STALKER
};
