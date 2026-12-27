use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Zombies you control get +1/+1 until end of turn." (CR 611.2c): the Zombies its controller controls as it resolves.
fn zombies_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::subtype_you_control_get(g, item, Subtype::Zombie, 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_ATTACK, effects::loot, "Whenever you attack, draw a card, then discard a card."),
        triggered(triggers::YOU_DRAW_A_CARD, zombies_get_plus_one, "Whenever you draw a card, Zombies you control get +1/+1 until end of turn."),
    ],
    ..oracle::TEMMET_NAKTAMUNS_WILL
};
