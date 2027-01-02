use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, reveal the top card of your library and put that card into
/// your hand. You gain life equal to its mana value." (CR 510.2, 701.20a). A land card has mana value 0, so no life is gained (CR 202.3a).
fn reveal_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(value) = library::reveal_top_to_hand(g, item.controller) {
        g.end_sentence();
        effects::gain_life(g, item, value as i32)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        reveal_and_gain_life,
        "Whenever this creature deals combat damage to a player, reveal the top card of your library and put that card into your hand. You gain life equal to its mana value.",
    )],
    ..oracle::AUGURY_ADEPT
};
