use cantrip_api::*;
use cantrip_mechanics::{kicker, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return all creatures to their owners' hands except for Merfolk, Krakens, Leviathans, Octopuses, and Serpents." (CR 400.3, 205.3m):
/// each creature with none of the five types, as the words of this card's text name them (CR 612.2), all at once.
fn return_all_but_the_sea(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let spared = [Subtype::Merfolk, Subtype::Kraken, Subtype::Leviathan, Subtype::Octopus, Subtype::Serpent].map(|s| words.subtype(s));
    let returning: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Creature) && !spared.iter().any(|&s| c.has_subtype(s))
        })
        .collect();
    g.return_to_hand(&returning);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{U}")),
    abilities: &[triggered(
        THIS_ENTERS,
        return_all_but_the_sea,
        "When Slinn Voda enters, if it was kicked, return all creatures to their owners' hands except for Merfolk, Krakens, Leviathans, Octopuses, and Serpents.",
    )
    .condition(kicker::was_kicked)],
    ..oracle::SLINN_VODA_THE_RISING_DEEP
};
