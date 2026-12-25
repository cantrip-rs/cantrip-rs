use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

/// "Your opponents can't cast spells this turn. End the combat phase." (CR 611.2a, 725.2, 725.2b): the restriction is in place first,
/// then the combat phase ends, and the spells and abilities on the stack (this spell included) are exiled with it.
fn opponents_cant_cast_then_end_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::opponents_cant_cast_spells_this_turn(g, item)?;
    g.end_the_combat_phase()
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], opponents_cant_cast_then_end_combat),
    cast_only_if: Some(combat::activate_only_during_combat),
    ..oracle::MANDATE_OF_PEACE
};
