use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When you sacrifice this creature, each opponent discards a card, you draw a card, and you gain 2 life." (CR 701.21, 603.10a):
/// a sacrifice trigger, so it follows this creature being sacrificed by any means and does not follow its dying.
fn when_you_sacrifice_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_discards_a_card(g, item)?;
    effects::draw(g, item, 1)?;
    effects::gain_life(g, item, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::sacrifice_a_creature, "At the beginning of your upkeep, sacrifice a creature."),
        triggered(
            triggers::YOU_SACRIFICE_THIS,
            when_you_sacrifice_this,
            "When you sacrifice this creature, each opponent discards a card, you draw a card, and you gain 2 life.",
        ),
    ],
    ..oracle::DAEMOGOTH_WOE_EATER
};
