use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all creatures with power 4 or greater. They can't be regenerated." (CR 701.8a, 701.19c): every creature whose power is 4
/// or greater as the spell resolves goes at once.
fn destroy_power_four_or_greater_no_regen(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let mut doomed = effects::creatures_on_the_battlefield(g);
    doomed.retain(|&id| g.chars(id).power.is_some_and(|power| power >= 4));
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_power_four_or_greater_no_regen), ..oracle::RETRIBUTION_OF_THE_MEEK };
