use cantrip_api::*;
use cantrip_mechanics::{harmonize, library};
use cantrip_oracle as oracle;

/// "Exile the top X cards of your library. You may play them until the end of your next turn." (CR 406.3, 601.2, 107.3):
/// the X announced for this spell, for either way of casting it; playing a card follows its own timing (the ruling).
fn exile_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_until_end_of_next_turn(g, item.controller, item.x as usize);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_to_play),
    ways: &[harmonize::way(mana("{X}{R}{R}"), "Harmonize {X}{R}{R}")],
    ..oracle::ZENITH_FESTIVAL
};
