use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "For each creature card in your graveyard, create a 2/2 black Zombie Knight creature token with menace" (CR 608.2h, 111.1): counted
/// once, as the ability resolves, and the tokens are created together.
fn a_zombie_knight_for_each_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = g.state().graveyard_cards(item.controller).filter(|&card| g.chars(card).is(CardType::Creature)).count();
    tokens::create(g, item.controller, &tokens::ZOMBIE_KNIGHT, creatures as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER,
        a_zombie_knight_for_each_creature_card,
        "Whenever Bladewing deals combat damage to a player or planeswalker, for each creature card in your graveyard, create a 2/2 black Zombie Knight creature token with menace.",
    )],
    ..oracle::BLADEWING_DEATHLESS_TYRANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_KNIGHT];
