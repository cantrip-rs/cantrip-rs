use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "You draw X cards and lose X life, where X is the number of Zombies you control" (CR 121.1, 119.3, 608.2h): X is counted
/// once as the ability resolves, the Muse among them while she is there; Zombie is read through the words of her text (CR
/// 612).
fn draw_and_lose_for_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let x = permanents_with_subtype_you_control(g, item.controller, zombie) as u32;
    g.draw(item.controller, x);
    g.lose_life(item.controller, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        draw_and_lose_for_zombies,
        "At the beginning of your upkeep, you draw X cards and lose X life, where X is the number of Zombies you control.",
    )],
    ..oracle::GRAVEBORN_MUSE
};
