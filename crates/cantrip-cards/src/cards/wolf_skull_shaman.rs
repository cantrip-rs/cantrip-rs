use cantrip_api::*;
use cantrip_mechanics::{kinship, tokens, triggers};
use cantrip_oracle as oracle;

/// "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with
/// this creature, you may reveal it. If you do, create a 2/2 green Wolf creature token."
fn kinship_wolf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if kinship::revealed(g, item)?.is_some() {
        tokens::create_a_wolf(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        kinship_wolf,
        "Kinship \u{2014} At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, create a 2/2 green Wolf creature token.",
    )],
    ..oracle::WOLF_SKULL_SHAMAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
