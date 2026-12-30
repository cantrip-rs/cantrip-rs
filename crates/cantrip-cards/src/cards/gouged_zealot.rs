use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_damages_each_creature_defending_player_controls::<1>,
        "Delirium \u{2014} Whenever this creature attacks, if there are four or more card types among cards in your graveyard, this creature deals 1 damage to each creature defending player controls.",
    )
    .condition(you_have_delirium)],
    ..oracle::GOUGED_ZEALOT
};
