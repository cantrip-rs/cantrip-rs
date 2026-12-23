use cantrip_api::*;
use cantrip_mechanics::effects::gain_life_equal_to_toughness_of;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice a creature. You gain life equal to that creature's toughness." (CR 701.21a, 119.3,
/// 608.2h): the creature is chosen when there is a choice, and its toughness is read as it last existed on the battlefield, so the
/// life is gained even though the creature is gone. Nothing is gained if there was no creature to sacrifice.
fn sacrifice_a_creature_and_gain_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = sacrifice_chosen(g, item.controller, item.object, 1, |chars| chars.is(CardType::Creature))?;
    if let Some(&creature) = sacrificed.permanents().first() {
        gain_life_equal_to_toughness_of(g, item.controller, creature)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        sacrifice_a_creature_and_gain_its_toughness,
        "At the beginning of your upkeep, sacrifice a creature. You gain life equal to that creature's toughness.",
    )],
    ..oracle::DOOMGAPE
};
