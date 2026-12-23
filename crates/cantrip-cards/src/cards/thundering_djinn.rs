use cantrip_api::*;
use cantrip_mechanics::{damage_target, history, targets, triggers};
use cantrip_oracle as oracle;

/// "It deals damage to any target equal to the number of cards you've drawn this turn" (CR 120.3, 121.1): counted as the trigger resolves.
fn damage_as_many_as_cards_drawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let drawn = history::drawn_this_turn(g, item.controller) as u32;
    damage_target(g, item, 0, drawn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        damage_as_many_as_cards_drawn,
        "Whenever this creature attacks, it deals damage to any target equal to the number of cards you've drawn this turn.",
    )
    .targets(&[targets::ANY])],
    ..oracle::THUNDERING_DJINN
};
