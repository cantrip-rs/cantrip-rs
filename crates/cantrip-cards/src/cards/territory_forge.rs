use cantrip_api::*;
use cantrip_mechanics::{statics, targets, triggers::{if_you_cast_it, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "When this artifact enters, if you cast it, exile target artifact or land." The card is exiled with Territory Forge (CR 607.2a),
/// so the static ability below finds it again; if the target is gone, nothing is exiled.
fn exile_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile_with(&[target], g.linked(item), false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, exile_target, "When this artifact enters, if you cast it, exile target artifact or land.").condition(if_you_cast_it).targets(&[targets::ARTIFACT_OR_LAND])],
    statics: &[static_ability(Layer::Ability, statics::itself, statics::has_activated_abilities_of_cards_exiled_with_it, "This artifact has all activated abilities of the exiled card.")],
    ..oracle::TERRITORY_FORGE
};
