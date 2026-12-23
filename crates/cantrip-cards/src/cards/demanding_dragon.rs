use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 5 damage to target opponent unless that player sacrifices a creature of their choice"
/// (CR 608.2c, 608.2d, 701.21a, 118.12): the target opponent chooses to sacrifice a creature, which they can only do if they
/// control one (CR 118.3), and otherwise takes the 5 damage. Nothing happens if that opponent is no longer a legal target.
fn five_damage_unless_target_opponent_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.target(0).player() else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, opponent), item.object, sacrifice(1, targets::filters::creature), &PAY_QUESTION)? {
        damage_target(g, item, 0, 5);
    }
    Ok(())
}

static PAY_QUESTION: Question = Question::new("Pay", "sacrifice a creature, or take 5 damage?", "", "Sacrifice a creature", "Take 5 damage").no_default();

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        five_damage_unless_target_opponent_sacrifices_a_creature,
        "When this creature enters, it deals 5 damage to target opponent unless that player sacrifices a creature of their choice.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::DEMANDING_DRAGON
};
