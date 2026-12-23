use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control explores. You may play an additional land this turn." The spell has one target, so if that
/// creature is gone on resolution the whole spell does nothing: no explore and no extra land (CR 608.2b).
fn explore_and_play_an_additional_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_explores(g, item)?;
    g.additional_land_plays(item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], explore_and_play_an_additional_land),
    ..oracle::ENTER_THE_UNKNOWN
};
