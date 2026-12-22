use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Rough: "Rough deals 2 damage to each creature without flying." (CR 120.3, 702.9): one damage event, a creature without flying.
pub static ROUGH: CardDef = CardDef { spell: spell(&[], effects::damage_each_creature_without_flying::<2>), ..oracle::ROUGH };

/// "Tumble deals 6 damage to each creature with flying." (CR 120.3, 702.9): one damage event for every creature with flying as
/// the spell resolves.
fn damage_each_flier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> =
        g.state().battlefield().iter().copied().filter(|&id| targets::has_flying_creature(g, id)).map(|id| (item.object, Target::Object(id), 6)).collect();
    g.damage_together(&hits);
    Ok(())
}

/// Tumble: "Tumble deals 6 damage to each creature with flying."
pub static TUMBLE: CardDef = CardDef { spell: spell(&[], damage_each_flier), ..oracle::TUMBLE };

pub static CARD: CardDef = CardDef { split: Some((&ROUGH, &TUMBLE)), ..oracle::ROUGH_TUMBLE };

pub static EXTRA: &[&CardDef] = &[&ROUGH, &TUMBLE];
