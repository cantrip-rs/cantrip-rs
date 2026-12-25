use cantrip_api::*;
use cantrip_mechanics::triggers::{self, DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_mechanics::{copy, delayed};
use cantrip_oracle as oracle;

/// "Sorcerous Elixir — Whenever this creature deals combat damage to a player, copy the next instant or sorcery spell you cast this
/// turn when you cast it. You may choose new targets for the copy." (CR 510.2, 603.2, 603.7b, 707.10): the trigger sets up a delayed
/// triggered ability (number 0 of the card's `delayed` list) that copies the next such spell its controller casts this turn, as
/// Flamehold Grappler's does. A spell cast after the first one is not copied.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        delayed::watch_for_the_next::<0>,
        "Sorcerous Elixir \u{2014} Whenever this creature deals combat damage to a player, copy the next instant or sorcery spell you cast this turn when you cast it. You may choose new targets for the copy.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_instant_or_sorcery),
        copy::copy_the_cast_spell,
        "copy the next instant or sorcery spell you cast this turn when you cast it. You may choose new targets for the copy.",
    )],
    ..oracle::TZAANGOR_SHAMAN
};
