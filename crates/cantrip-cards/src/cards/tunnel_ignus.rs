use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::AN_OPPONENTS_SECOND_LAND_ENTERS;
use cantrip_oracle as oracle;

/// "This creature deals 3 damage to that player" (CR 120.1): the opponent the second land entered under.
fn three_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        AN_OPPONENTS_SECOND_LAND_ENTERS,
        three_damage_to_that_player,
        "Whenever a land enters under an opponent's control, if that player had another land enter the battlefield under their control this turn, this creature deals 3 damage to that player.",
    )],
    ..oracle::TUNNEL_IGNUS
};
