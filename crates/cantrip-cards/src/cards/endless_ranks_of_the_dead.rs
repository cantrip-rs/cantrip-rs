use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, tokens, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Create X 2/2 black Zombie creature tokens, where X is half the number of Zombies you control, rounded down" (CR 107.1a,
/// 608.2h): X is counted once, as the ability resolves; "Zombies" are permanents with the type, read through the words of this
/// enchantment's text (CR 612.2).
fn zombies_for_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let half = permanents_with_subtype_you_control(g, item.controller, zombie) / 2;
    tokens::create(g, item.controller, &tokens::ZOMBIE, half as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        zombies_for_half,
        "At the beginning of your upkeep, create X 2/2 black Zombie creature tokens, where X is half the number of Zombies you control, rounded down.",
    )],
    ..oracle::ENDLESS_RANKS_OF_THE_DEAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
