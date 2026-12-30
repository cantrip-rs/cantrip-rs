use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_of_chosen_color),
        effects::that_player_loses_life::<1>,
        "Whenever a player casts a spell of the chosen color, that player loses 1 life.",
    )],
    ..oracle::CURSE_OF_WIZARDRY
};
