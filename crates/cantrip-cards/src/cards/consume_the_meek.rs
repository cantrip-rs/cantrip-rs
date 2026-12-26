use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy each creature with mana value 3 or less. They can't be regenerated" (CR 202.3, 701.19c): every one on the battlefield,
/// whoever controls it, all destroyed at once.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.mana_value(id) <= 3).collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::CONSUME_THE_MEEK };
