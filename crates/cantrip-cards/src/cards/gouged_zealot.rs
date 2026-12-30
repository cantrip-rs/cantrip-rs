use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS, you_have_delirium};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to each creature defending player controls" (CR 508.5, 120.2): those there as the ability resolves.
fn one_damage_to_each_of_the_defenders_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_defending_player_controls(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        one_damage_to_each_of_the_defenders_creatures,
        "Delirium \u{2014} Whenever this creature attacks, if there are four or more card types among cards in your graveyard, this creature deals 1 damage to each creature defending player controls.",
    )
    .condition(you_have_delirium)],
    ..oracle::GOUGED_ZEALOT
};
