use cantrip_api::*;
use cantrip_mechanics::{effects, subtype_permanents_with_different_names, triggers};
use cantrip_oracle as oracle;

/// "You draw four cards and you lose 4 life" (CR 121.1, 119.3).
fn draw_four_and_lose_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 4);
    g.lose_life(item.controller, 4);
    Ok(())
}

/// "If you control four or more Demons with different names" (CR 603.4, 201.2a-b): asked as the ability triggers and again as it
/// resolves, the creature type read through the words of this enchantment's text (CR 612.2).
fn four_demons_with_different_names(q: &dyn Query, asker: &Asker) -> bool {
    subtype_permanents_with_different_names(q, asker.controller, q.words(asker.source).subtype(Subtype::Demon)) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, draw_four_and_lose_four, "When this enchantment enters, you draw four cards and you lose 4 life."),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::you_win_the_game,
            "At the beginning of your upkeep, if you control four or more Demons with different names, you win the game.",
        )
        .condition(four_demons_with_different_names),
    ],
    ..oracle::LILIANAS_CONTRACT
};
