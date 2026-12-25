use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player gains 1 life." (CR 119.3): the chosen player gains one life.
fn target_player_gains_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_gains_life(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{W}"), target_player_gains_1_life, "{2}{W}: Target player gains 1 life.").targets(&[targets::PLAYER]),
        ability(cost("{2}{B}"), effects::each_player_loses_life::<1>, "{2}{B}: Each player loses 1 life."),
    ],
    ..oracle::ORZHOV_GUILDMAGE
};
