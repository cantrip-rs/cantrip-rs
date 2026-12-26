use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target permanent. Target player draws four cards. Take an extra turn after this one. Exile Rise of the Eldrazi" (CR 608.2b-c):
/// four instructions in order; one illegal target leaves the others as they are.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    effects::target_player_draws(g, item, 1, 4);
    effects::take_an_extra_turn(g, item)?;
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT, targets::PLAYER], effect),
    ..oracle::RISE_OF_THE_ELDRAZI
};
