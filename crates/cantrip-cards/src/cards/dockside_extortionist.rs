use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, create X Treasure tokens, where X is the number of artifacts and enchantments your opponents control."
/// X is counted as the ability resolves (CR 608.2h), over the permanents on the battlefield then; it is zero when no opponent has one.
fn treasures_for_opponents_artifacts_and_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.controller(id) != item.controller && (g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment)))
        .count() as u32;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, count, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        treasures_for_opponents_artifacts_and_enchantments,
        "When this creature enters, create X Treasure tokens, where X is the number of artifacts and enchantments your opponents control.",
    )],
    ..oracle::DOCKSIDE_EXTORTIONIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
