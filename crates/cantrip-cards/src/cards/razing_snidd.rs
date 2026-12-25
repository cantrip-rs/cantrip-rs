use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each player sacrifices a land of their choice." (CR 701.21a, 101.4): every player, the
/// controller included, chooses and sacrifices one land, in turn order from the active player.
fn each_player_sacrifices_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::each_player_sacrifices(g, item.object, 1, |q, id| q.chars(id).is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_a_creature_of_either_color_you_control::<{ Color::Black as u8 }, { Color::Red as u8 }>,
            "When this creature enters, return a black or red creature you control to its owner's hand.",
        ),
        triggered(THIS_ENTERS, each_player_sacrifices_a_land, "When this creature enters, each player sacrifices a land of their choice."),
    ],
    ..oracle::RAZING_SNIDD
};
