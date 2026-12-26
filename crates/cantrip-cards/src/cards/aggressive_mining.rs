use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You can't play lands" (CR 305.1, 101.2): only the controller of this enchantment is kept from playing lands; a player
/// who is not its controller is unaffected. The rule's `player` is the one who would play.
fn you_cant_play_lands(_: &dyn Query, asker: &Asker, player: PlayerId, _: ObjectId, _: CardId) -> bool {
    player != asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::land),
        |g, item| effects::draw(g, item, 2),
        "Sacrifice a land: Draw two cards. Activate only once each turn.",
    )
    .once_each_turn()],
    land_play_rules: &[you_cant_play_lands],
    ..oracle::AGGRESSIVE_MINING
};
