use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You gain life equal to the greatest toughness among other creatures you control" (CR 119.3, 608.2h): read as the ability
/// resolves. With no other creature, or none with a toughness above 0, that is no life (CR 107.1b).
fn gain_life_equal_to_the_greatest_toughness_among_other_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .filter_map(|id| g.chars(id).toughness)
        .max()
        .unwrap_or(0);
    effects::gain_life(g, item, greatest.max(0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_life_equal_to_the_greatest_toughness_among_other_creatures,
        "When this creature enters, you gain life equal to the greatest toughness among other creatures you control.",
    )],
    ..oracle::FLOURISHING_HUNTER
};
