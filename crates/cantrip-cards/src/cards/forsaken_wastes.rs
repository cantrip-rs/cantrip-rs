use cantrip_api::*;
use cantrip_mechanics::{effects, statics::players_cant_gain_life, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_PLAYERS_UPKEEP,
            effects::that_player_loses_life::<1>,
            "At the beginning of each player's upkeep, that player loses 1 life.",
        ),
        triggered(
            when(EventMask::BECAME_TARGET, triggers::this_becomes_the_target_of_a_spell_about_the_spell),
            effects::subjects_controller_loses_life::<5>,
            "Whenever this enchantment becomes the target of a spell, that spell's controller loses 5 life.",
        ),
    ],
    cant_gain_life: &[players_cant_gain_life],
    ..oracle::FORSAKEN_WASTES
};
