use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all nonenchantment creatures." (CR 701.8a): every creature that is not an enchantment, whoever controls it, destroyed at once.
fn destroy_all_nonenchantment_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).is(CardType::Enchantment)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_nonenchantment_creatures), ..oracle::EXTINGUISH_ALL_HOPE };
