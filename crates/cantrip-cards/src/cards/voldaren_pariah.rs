use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent sacrifices three creatures of their choice" (CR 701.21a): all they have when they control fewer.
fn target_opponent_sacrifices_three_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, opponent, item.object, 3, |chars| chars.is(CardType::Creature))?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_TRANSFORMS,
        target_opponent_sacrifices_three_creatures,
        "When this creature transforms into Abolisher of Bloodlines, target opponent sacrifices three creatures of their choice.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ABOLISHER_OF_BLOODLINES
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(3, targets::filters::another_creature),
        effects::transform_self,
        "Sacrifice three other creatures: Transform this creature.",
    )],
    madness: Some(mana("{B}{B}{B}")),
    back: Some(&BACK),
    ..oracle::VOLDAREN_PARIAH
};
