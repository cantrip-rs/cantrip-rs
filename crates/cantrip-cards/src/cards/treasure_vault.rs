use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X Treasure tokens." (CR 111.10a, 107.3a): X is the one announced for the ability, whose cost counted it twice
/// ({X}{X}); the Treasures are made together (CR 701.7a), none for an X of 0.
fn create_x_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, item.x, false)?;
    Ok(())
}

/// "{T}: Add {C}." is its mana ability (CR 605.1a); being an artifact and a land is its type line (CR 205.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{X}{X}, {T}").and(SACRIFICE_THIS), create_x_treasures, "{X}{X}, {T}, Sacrifice this land: Create X Treasure tokens."),
    ],
    ..oracle::TREASURE_VAULT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
