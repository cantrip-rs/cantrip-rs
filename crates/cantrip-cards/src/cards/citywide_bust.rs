use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all creatures with toughness 4 or greater" (CR 701.8a, 208.1): every creature on the battlefield whose toughness is 4 or
/// more, whoever controls it, destroyed at once.
fn destroy_all_creatures_with_toughness_4_or_greater(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).toughness.is_some_and(|t| t >= 4)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_creatures_with_toughness_4_or_greater),
    ..oracle::CITYWIDE_BUST
};
