use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, statics};
use cantrip_oracle as oracle;

/// "Sacrifice this enchantment: Regenerate all Werewolf creatures you control." (CR 701.19a, 113.7a): each Werewolf its controller
/// controls as the ability resolves gets a regeneration shield, read as one instruction. A Werewolf that leaves first gets none
/// (CR 400.7).
fn regenerate_all_werewolves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let werewolf = g.words(item.object).subtype(Subtype::Werewolf);
    let is_one = |id: ObjectId| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(werewolf);
    let werewolves: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| is_one(id)).collect();
    g.one_instruction(&mut |g| {
        for &object in &werewolves {
            regenerate::permanent(g, item.object, object);
        }
        Ok(())
    })
}

/// One static ability in two layers (CR 613.6): trample in layer 6 (CR 613.1f), +1/+0 in layer 7c (CR 613.4c).
const TEXT: &str = "Werewolf creatures you control get +1/+0 and have trample.";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, regenerate_all_werewolves, "Sacrifice this enchantment: Regenerate all Werewolf creatures you control.")],
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Werewolf) }>, statics::have_trample, TEXT),
        static_ability(Layer::PtModify, statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Werewolf) }>, statics::plus_pt::<1, 0>, TEXT).continues(),
    ],
    ..oracle::FULL_MOONS_RISE
};
