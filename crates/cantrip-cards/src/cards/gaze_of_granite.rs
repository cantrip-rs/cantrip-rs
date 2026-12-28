use cantrip_api::*;
use cantrip_mechanics::effects::destroy_nonland_permanents_with_mana_value_at_most;
use cantrip_oracle as oracle;

/// "Destroy each nonland permanent with mana value X or less." (CR 701.8a, 202.3, 107.3a): all at once; a token's mana value
/// is 0 unless it copies a card with a mana cost (the 2013-04-15 ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_nonland_permanents_with_mana_value_at_most(g, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::GAZE_OF_GRANITE };
