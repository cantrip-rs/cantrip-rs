use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_on_a_turn_not_theirs),
        effects::that_player_draws::<1>,
        "Whenever a player casts a spell, if it's not their turn, that player draws a card.",
    )],
    ..oracle::GLADEMUSE
};
