use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. All creatures get -3/-3 until end of turn." (CR 701.8a, 611.2c): the destruction, then the sentence
/// that pumps every creature, every creature on the battlefield as this resolves, the destroyed one already gone.
fn destroy_target_creature_then_all_creatures_get_minus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    effects::all_creatures_get::<-3, -3>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_target_creature_then_all_creatures_get_minus_three),
    ..oracle::BLIGHT_GRENADE
};
