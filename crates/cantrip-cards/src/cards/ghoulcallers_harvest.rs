use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

/// "Create X 2/2 black Zombie creature tokens with decayed, where X is half the number of creature cards in your graveyard, rounded
/// up." The count is taken as the spell resolves, before it goes to the graveyard or to exile (CR 608.2h, 107.1a).
fn ghoulcallers_harvest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cantrip_mechanics::creature_cards_in_graveyard(g, item.controller).div_ceil(2) as u32;
    tokens::create(g, item.controller, &tokens::ZOMBIE_DECAYED, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], ghoulcallers_harvest),
    ways: &[flashback::way(cost("{3}{B}{G}"), "Flashback {3}{B}{G}")],
    ..oracle::GHOULCALLERS_HARVEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
