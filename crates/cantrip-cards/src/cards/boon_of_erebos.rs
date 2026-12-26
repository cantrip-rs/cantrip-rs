use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 until end of turn. Regenerate it. You lose 2 life." (CR 611.2a, 701.19a, 119.4): the printed order.
fn target_creature_gets_regenerates_and_you_lose_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 0>(g, item)?;
    g.end_sentence();
    regenerate::target(g, item, 0);
    g.lose_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_creature_gets_regenerates_and_you_lose_two),
    ..oracle::BOON_OF_EREBOS
};
