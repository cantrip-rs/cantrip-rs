use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

/// "For each creature token on the battlefield, its controller creates a token that's a copy of that creature" (CR 111.1, 707.2, 101.4): the
/// creature tokens there as this resolves, whoever controls them, and all the copies are created together.
fn copy_each_creature_token(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let copies: Vec<(Copiable, PlayerId)> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.obj(id).token)
        .map(|id| (g.copiable_values(id), g.controller(id)))
        .collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], copy_each_creature_token),
    ways: &[flashback::way(cost("{4}{G}{G}{G}"), "Flashback {4}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::PARALLEL_EVOLUTION
};
