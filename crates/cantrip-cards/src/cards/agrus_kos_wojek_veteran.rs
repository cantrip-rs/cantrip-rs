use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Attacking red creatures get +2/+0 and attacking white creatures get +0/+2 until end of turn" (CR 611.2c, 105.2): two sets of
/// the creatures attacking as the ability resolves, whoever controls them, each by its colors then; a red-and-white creature gets
/// both (CR 613.4c). None that attack later. The colour words are read as the text says them now (CR 612.2), so a text-changing
/// effect can change which colours are pumped.
fn attacking_red_and_white_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // One instruction: the two pumps are one sentence, and a red-and-white creature gets both at once.
    g.one_instruction(&mut |g| {
        effects::pump_creatures_where(g, item.object, |g, id| g.is_attacking(id) && g.chars(id).colors.has(g.words(item.object).color(Color::Red)), 2, 0);
        effects::pump_creatures_where(g, item.object, |g, id| g.is_attacking(id) && g.chars(id).colors.has(g.words(item.object).color(Color::White)), 0, 2);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        attacking_red_and_white_creatures,
        "Whenever Agrus Kos attacks, attacking red creatures get +2/+0 and attacking white creatures get +0/+2 until end of turn.",
    )],
    ..oracle::AGRUS_KOS_WOJEK_VETERAN
};
