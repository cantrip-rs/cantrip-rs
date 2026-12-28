use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, create two 1/1 white Human Soldier creature tokens and you gain 2 life." (CR 603.6a).
fn two_soldiers_and_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 2)?;
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, two_soldiers_and_two_life, "When this enchantment enters, create two 1/1 white Human Soldier creature tokens and you gain 2 life."),
        ability(cost("{2}{W}").and(SACRIFICE_THIS), effects::scry_two, "{2}{W}, Sacrifice this enchantment: Scry 2."),
    ],
    ..oracle::OMEN_OF_THE_SUN
};
