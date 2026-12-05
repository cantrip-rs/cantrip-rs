use cantrip_api::*;
use cantrip_mechanics::{double, triggers};
use cantrip_oracle as oracle;

/// "Double the power and toughness of each creature you control until end of turn": the creatures its controller has as the
/// ability resolves, each one's power and toughness read then and fixed (CR 701.10a-b, 608.2h) - a creature that gets bigger
/// later in the turn, or enters later, is not doubled again; each Unnatural Growth's ability doubles what the last left (the
/// rulings).
fn double_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    double::power_and_toughness_of_each(g, item.object, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        double_each_creature_you_control,
        "At the beginning of each combat, double the power and toughness of each creature you control until end of turn.",
    )],
    ..oracle::UNNATURAL_GROWTH
};
