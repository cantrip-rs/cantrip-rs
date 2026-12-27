use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, this creature deals 2 damage to you for each Treasure you control" (CR 120.3, 111.10a): the
/// Treasures counted as the ability resolves; none means no damage.
fn two_damage_for_each_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let treasures = tokens::treasures_controlled(g, item.controller).len() as u32;
    g.damage(item.object, Target::Player(item.controller), 2 * treasures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_UPKEEP,
            two_damage_for_each_treasure,
            "At the beginning of your upkeep, this creature deals 2 damage to you for each Treasure you control.",
        ),
        ability(cost("{T}"), tokens::create_a_treasure, "{T}: Create a Treasure token."),
    ],
    ..oracle::BLACK_MARKET_TYCOON
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
