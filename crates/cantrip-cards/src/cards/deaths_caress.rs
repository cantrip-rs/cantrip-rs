use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. If that creature was a Human, you gain life equal to its toughness." (CR 115.1, 701.8a, 119.3). Whether
/// it was a Human is read before it is destroyed; the life is its toughness, as it was when it left (CR 608.2h). A Human that is
/// not destroyed (it is indestructible, or it regenerates) still gives you the life.
fn destroy_and_gain_life_if_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let human = g.chars(creature).has_subtype(g.words(item.object).subtype(Subtype::Human));
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    if human {
        effects::gain_life_equal_to_toughness_of(g, item.controller, creature)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_and_gain_life_if_human),
    ..oracle::DEATHS_CARESS
};
