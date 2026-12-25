use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    commander_tax_in_life: true,
    abilities: &[triggered(
        triggers::A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER,
        effects::that_player_loses_life::<2>,
        "Whenever a player casts a spell, they lose 2 life.",
    )],
    ..oracle::LIESA_SHROUD_OF_DUSK
};
