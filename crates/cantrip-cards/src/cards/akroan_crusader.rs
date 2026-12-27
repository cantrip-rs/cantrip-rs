use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, create a 1/1 red Soldier creature token with haste." (CR 603.2, 601.2c, 111.1).
fn create_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER_RED_HASTE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        create_soldier,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, create a 1/1 red Soldier creature token with haste.",
    )],
    ..oracle::AKROAN_CRUSADER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_RED_HASTE];
