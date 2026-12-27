use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted permanent's controller sacrifices a nonland permanent of their choice, then that player loses 1 life" (CR 701.21a,
/// 119.3): the player who controls the permanent the Aura is attached to as this resolves or, if either has left by then, who last
/// controlled the one it was attached to (CR 608.2h). They lose the life with nothing to sacrifice too (CR 609.3).
fn its_controller_sacrifices_then_loses_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(enchanted) = g.obj(item.object).attached_to else { return Ok(()) };
    let player = g.controller(enchanted);
    sacrifice_chosen(g, player, item.object, 1, |chars| !chars.is(CardType::Land))?;
    g.lose_life(player, 1);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        its_controller_sacrifices_then_loses_1_life,
        "At the beginning of your upkeep, enchanted permanent's controller sacrifices a nonland permanent of their choice, then that player loses 1 life.",
    )],
    ..oracle::STRANGLING_GRASP
};

/// "This creature can't block." (CR 604.1) is the keyword.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::return_it_transformed_attached_to_first_target,
        "When this creature dies, return it to the battlefield transformed under your control attached to target creature or planeswalker an opponent controls.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS])],
    back: Some(&BACK),
    ..oracle::VENGEFUL_STRANGLER
};
