use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_about_it),
        effects::counter_that_spell_unless_that_player_pays::<3>,
        "Whenever a player casts a spell, counter it unless that player pays {3}.",
    )],
    ..oracle::NETHER_VOID
};
