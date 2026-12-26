use cantrip_api::*;
use cantrip_mechanics::{monstrosity, triggers};
use cantrip_oracle as oracle;

/// "When this creature becomes monstrous, exile all artifacts and enchantments." (CR 406.2, 608.2c): every artifact and every
/// enchantment on the battlefield, whoever controls it, is exiled in one move. The creature itself is not an artifact or an
/// enchantment, so it stays.
fn exile_all_artifacts_and_enchantments(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment))
        .collect();
    g.exile_all(&doomed);
    Ok(())
}

const MONSTROSITY: &str = "{5}{W}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, exile all artifacts and enchantments.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{W}{W}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, exile_all_artifacts_and_enchantments, TRIGGER),
    ],
    ..oracle::KALEMNES_CAPTAIN
};
