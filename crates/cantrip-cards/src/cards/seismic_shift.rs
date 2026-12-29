use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Up to two target creatures can't block this turn." (CR 701.8a, 509.1b, 608.2c): the creatures are the targets
/// after the land, those still legal as the spell begins to resolve (CR 608.2b). The land is destroyed first; a land creature named for
/// both can't block if it is not destroyed.
fn destroy_target_land_then_up_to_two_creatures_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = (1..item.target_count as usize).filter_map(|slot| targets::object(g, item, slot)).collect();
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND, targets::CREATURE.between(0, 2)], destroy_target_land_then_up_to_two_creatures_cant_block),
    ..oracle::SEISMIC_SHIFT
};
