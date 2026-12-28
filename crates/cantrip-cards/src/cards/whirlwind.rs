use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all creatures with flying." (CR 701.8a): every creature on the battlefield with flying, whoever controls it, destroyed
/// at once. Flying is read from the creature's characteristics as the spell resolves (CR 608.2c, 613.1f), so a creature that
/// gained or lost it counts as it is then.
fn destroy_all_flyers(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).keywords.has(Keyword::Flying)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_flyers), ..oracle::WHIRLWIND };
