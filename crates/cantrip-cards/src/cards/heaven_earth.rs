use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Heaven deals X damage to each creature with flying." (CR 120.3): one damage event for each such creature, all together.
fn heaven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = item.x as u32;
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| targets::has_flying_creature(g, id))
        .map(|id| (item.object, Target::Object(id), amount))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static HEAVEN: CardDef = CardDef { spell: spell(&[], heaven), ..oracle::HEAVEN };

/// "Earth deals X damage to each creature without flying." (CR 120.3): creatures on the battlefield that do not have flying.
fn earth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = item.x as u32;
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !targets::has_flying_creature(g, id))
        .map(|id| (item.object, Target::Object(id), amount))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static EARTH: CardDef = CardDef { spell: spell(&[], earth), ..oracle::EARTH };

pub static CARD: CardDef = CardDef { split: Some((&HEAVEN, &EARTH)), ..oracle::HEAVEN_EARTH };
pub static EXTRA: &[&CardDef] = &[&HEAVEN, &EARTH];
