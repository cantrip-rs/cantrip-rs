use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, regenerate};
use cantrip_oracle as oracle;

/// "Regenerate each creature you control" (CR 701.19a): the creatures its controller has as the spell resolves, each one shielded
/// until end of turn; a creature that leaves before then is not regenerated (CR 400.7).
fn regenerate_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    for creature in creatures {
        regenerate::permanent(g, item.object, creature);
    }
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2) and neither has a target. Entwined, the regeneration comes first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(regenerate_each_creature_you_control, "Regenerate each creature you control."),
    mode(effects::damage_each_creature_and_player::<1>, "Wail of the Nim deals 1 damage to each creature and each player."),
]);

/// "Entwine {B}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{B}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {B} (choose both)"],
    ..oracle::WAIL_OF_THE_NIM
};
