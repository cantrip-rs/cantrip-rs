use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{damage_target, effects, lands, targets, tokens};
use cantrip_oracle as oracle;

/// "When this enchantment enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle"
/// (CR 701.23): not optional, though the player may find nothing, and the library is shuffled either way.
fn fetch_a_basic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)
}

/// "You gain 2 life and draw two cards. Target opponent loses 2 life. This enchantment deals 2 damage to up to one target
/// creature. You create a 2/2 green Bear creature token." Each part is done as its target allows (CR 608.2b): an illegal
/// opponent loses nothing, and an illegal or absent creature takes no damage, while the rest of the ability still happens.
/// The damage is dealt by this enchantment as it last existed, sacrificed as the cost was paid (CR 113.7a).
fn sacrifice_for_the_world_tree(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 2);
    effects::draw(g, item, 2)?;
    g.end_sentence();
    if let Some(opponent) = targets::player(g, item, 0) {
        g.lose_life(opponent, 2);
    }
    g.end_sentence();
    damage_target(g, item, 1, 2);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::BEAR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            fetch_a_basic,
            "When this enchantment enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
        ),
        ability(
            cost("{2}{W}{U}{B}{R}{G}").and(SACRIFICE_THIS),
            sacrifice_for_the_world_tree,
            "{2}{W}{U}{B}{R}{G}, Sacrifice this enchantment: You gain 2 life and draw two cards. Target opponent loses 2 life. This enchantment deals 2 damage to up to one target creature. You create a 2/2 green Bear creature token.",
        )
        .targets(&[targets::OPPONENT, up_to_one(targets::creature_filter)]),
    ],
    ..oracle::PATH_TO_THE_WORLD_TREE
};
