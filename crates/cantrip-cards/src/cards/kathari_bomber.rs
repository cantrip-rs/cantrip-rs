use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers, unearth};
use cantrip_oracle as oracle;

/// "When this creature deals combat damage to a player, create two 1/1 red Goblin creature tokens and sacrifice this creature"
/// (CR 510.2, 111.1, 701.21a): the tokens first, then this creature is sacrificed.
fn goblins_then_sacrifice_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_goblins::<2>(g, item)?;
    effects::sacrifice_self(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            goblins_then_sacrifice_this,
            "When this creature deals combat damage to a player, create two 1/1 red Goblin creature tokens and sacrifice this creature.",
        ),
        unearth::ability(mana("{3}{B}{R}"), "Unearth {3}{B}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::KATHARI_BOMBER
};
