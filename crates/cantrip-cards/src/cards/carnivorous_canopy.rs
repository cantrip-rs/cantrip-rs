use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact, enchantment, or creature with flying. If that permanent's mana value was 3 or less, proliferate."
/// (CR 701.8a, 701.34a): the mana value is read before the destroy, which is the value the permanent last had (CR 608.2h). With its
/// only target illegal the spell does nothing at all (CR 608.2b), so no value is read and nothing proliferates.
fn destroy_then_proliferate_if_cheap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cheap = targets::object(g, item, 0).is_some_and(|id| g.mana_value(id) <= 3);
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    if cheap {
        effects::proliferate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_ENCHANTMENT_OR_CREATURE_WITH_FLYING], destroy_then_proliferate_if_cheap),
    ..oracle::CARNIVOROUS_CANOPY
};
