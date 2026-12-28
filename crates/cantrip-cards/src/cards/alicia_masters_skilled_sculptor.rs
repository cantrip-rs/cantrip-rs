use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            tokens::create_a_treasure,
            "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a Treasure token.",
        )
        .condition(history::you_cast_a_noncreature_spell_this_turn),
        triggered(
            triggers::YOUR_END_STEP,
            effects::each_player_gains_control_of_the_creatures_they_own,
            "Sense the Good — At the beginning of your end step, each player gains control of all creatures they own.",
        ),
    ],
    ..oracle::ALICIA_MASTERS_SKILLED_SCULPTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
