use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Flip a coin. If you win the flip, destroy all creatures with power 2 or less. If you lose the flip, destroy all creatures
/// with power 3 or greater." Each power is read as the spell resolves (CR 608.2h, 705.1); creatures with no power are not
/// among them.
fn flip_then_destroy_by_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.chars(id).power.is_some_and(|p| if won { p <= 2 } else { p >= 3 }))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], flip_then_destroy_by_power), ..oracle::PUPPETS_VERDICT };
