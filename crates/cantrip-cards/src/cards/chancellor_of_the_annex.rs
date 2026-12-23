use cantrip_api::*;
use cantrip_mechanics::{effects, opening_hand, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    opening_reveal: Some(opening_hand::when_each_opponent_casts_their_first_spell),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_about_it),
        effects::counter_that_spell_unless_that_player_pays::<1>,
        "Whenever an opponent casts a spell, counter it unless that player pays {1}.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, opening_hand::that_player_casts_a_spell),
        effects::counter_that_spell_unless_that_player_pays::<1>,
        "when each opponent casts their first spell of the game, counter that spell unless that player pays {1}.",
    )],
    ..oracle::CHANCELLOR_OF_THE_ANNEX
};
