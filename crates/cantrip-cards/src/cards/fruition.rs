use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 1 life for each Forest on the battlefield." (CR 119.3, 305.6): every permanent with that land type, whoever controls
/// it, counted as the spell resolves (CR 608.2h). "Forest" is read through the words of this card's text (CR 612.2).
fn gain_1_life_for_each_forest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let forest = g.words(item.object).subtype(Subtype::Forest);
    let forests = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(forest)).count() as i32;
    effects::gain_life(g, item, forests)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_1_life_for_each_forest),
    ..oracle::FRUITION
};
