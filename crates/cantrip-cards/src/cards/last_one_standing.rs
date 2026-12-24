use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Choose a creature at random, then destroy the rest." (CR 608.2c, 701.8a): one creature of all on the battlefield as the spell
/// resolves, whoever controls it and untargeted.
fn destroy_all_but_one_at_random(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let Some(kept) = library::random_of(g, &creatures) else { return Ok(()) };
    let doomed: Vec<ObjectId> = creatures.into_iter().filter(|&c| c != kept).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_but_one_at_random),
    ..oracle::LAST_ONE_STANDING
};
