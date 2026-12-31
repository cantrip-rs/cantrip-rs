use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with flying. Sagittars' Volley deals 1 damage to each creature with flying your opponents
/// control." (CR 608.2c): the creatures are those there after the destruction, a target that survived among them. With the
/// target illegal the spell does not resolve (CR 608.2b).
fn volley(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    effects::damage_each_creature_where(g, item, 1, |g, id| g.chars(id).keywords.has(Keyword::Flying) && opponents.contains(&g.controller(id)));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_WITH_FLYING], volley), ..oracle::SAGITTARS_VOLLEY };
