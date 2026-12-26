use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_one_of, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice a Snake" (CR 701.21a): a permanent you control with the subtype the ability's text names (CR 612), Shisato itself among them.
fn sacrifice_a_snake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let snake = g.words(item.object).subtype(Subtype::Snake);
    let snakes: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(snake)).collect();
    sacrifice_one_of(g, item.controller, item.object, 1, snakes)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, sacrifice_a_snake, "At the beginning of your upkeep, sacrifice a Snake."),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            |g, item| effects::that_player_skips_their_next(g, item, SkippedPart::UntapStep),
            "Whenever Shisato deals combat damage to a player, that player skips their next untap step.",
        ),
    ],
    ..oracle::SHISATO_WHISPERING_HUNTER
};
