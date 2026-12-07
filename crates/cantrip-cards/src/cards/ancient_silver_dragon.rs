use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_oracle as oracle;

/// "Roll a d20. Draw cards equal to the result. You have no maximum hand size for the rest of the game." (CR 706.2,
/// 121.2, 402.2): the result once any modifier applies, one instruction to draw that many, carried out as that many
/// individual draws; a result below zero draws none (CR 107.1b). The hand-size effect is the next sentence's instruction,
/// "you" being the ability's controller (CR 109.5), and lasts for the rest of the game (CR 611.2a) though the dragon
/// leaves or changes hands.
fn roll_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let result = g.roll_die(item.controller, 20).result;
    g.draw(item.controller, result.max(0) as u32);
    g.end_sentence();
    g.add_player_effect(item.controller, item.object, EffectKind::MaximumHandSize(None), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        roll_and_draw,
        "Whenever this creature deals combat damage to a player, roll a d20. Draw cards equal to the result. You have no maximum hand size for the rest of the game.",
    )],
    ..oracle::ANCIENT_SILVER_DRAGON
};
