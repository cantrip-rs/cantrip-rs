use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature. It can't be regenerated. You gain life equal to its toughness." (CR 115.1, 701.8a, 701.19c, 119.3).
/// The creature is destroyed with no regeneration shield able to replace it; the life is its toughness as it was when it left
/// (CR 608.2h). An indestructible creature is not destroyed, and you still gain the life.
fn destroy_no_regen_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::destroy_first_target_no_regen(g, item)?;
    g.end_sentence();
    effects::gain_life_equal_to_toughness_of(g, item.controller, creature)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], destroy_no_regen_and_gain_life),
    ..oracle::SEVER_SOUL
};
