use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return up to three target creatures your opponents control to their owners' hands. Scry 1."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS.between(0, 3)], effect), ..oracle::SEA_GODS_REVENGE };
