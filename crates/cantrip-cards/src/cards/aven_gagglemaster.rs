use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 2 life for each creature you control with flying." (CR 119.3, 608.2c): counted as the
/// ability resolves; the creature that has the ability counts too if it is still on the battlefield (it has flying itself).
fn gain_2_life_for_each_flyer(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let flyers = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has(Keyword::Flying))
        .count() as i32;
    effects::gain_life(g, item, 2 * flyers)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_2_life_for_each_flyer,
        "When this creature enters, you gain 2 life for each creature you control with flying.",
    )],
    ..oracle::AVEN_GAGGLEMASTER
};
