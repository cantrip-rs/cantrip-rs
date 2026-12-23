use cantrip_api::*;
use cantrip_mechanics::{library, pump};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a nonland card. This creature gets +X/+0 until end of turn, where X is
/// that card's mana value. Put the revealed cards on the bottom of your library in any order." The library is revealed and reordered
/// also when this creature has left the battlefield: only the pump then does nothing (CR 400.7, 608.2c).
fn reveal_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_until_nonland_for_its_mana_value_then_bottom(g, item, |g, x| {
        pump(g, item.object, item.object, x, 0);
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}"),
        reveal_and_grow,
        "{2}{R}: Reveal cards from the top of your library until you reveal a nonland card. This creature gets +X/+0 until end of turn, where X is that card's mana value. Put the revealed cards on the bottom of your library in any order.",
    )],
    ..oracle::GOBLIN_MACHINIST
};
