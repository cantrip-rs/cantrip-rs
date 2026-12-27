use cantrip_api::*;
use cantrip_mechanics::{history, spent, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Create a Treasure token for each mana from a Treasure spent to cast it" (CR 106.3, 601.2h, 111.10a): counted by the mana, not by
/// the Treasures that made it, and all the tokens are created together.
fn create_a_treasure_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spent = history::cast_of(g, item.object).map_or(0, |cast| g.history().mana_from_spent_to_cast(cast.spell, SourceKind::Treasure));
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, spent, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        create_a_treasure_for_each,
        "When this creature enters, if mana from a Treasure was spent to cast it, create a Treasure token for each mana from a Treasure spent to cast it.",
    )
    .condition(spent::mana_from_a_treasure_spent_to_cast_this)],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::MARUT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
