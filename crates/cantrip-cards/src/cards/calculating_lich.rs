use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player loses 1 life" (CR 119.3): the opponent the creature attacked, whatever has become of the creature.
fn that_player_loses_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(PlayerId(item.data[1] as u8), 1);
    Ok(())
}

/// "Whenever a creature attacks one of your opponents" (CR 508.3a): any creature, whoever controls it, once for each.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_one_of_your_opponents),
        that_player_loses_1_life,
        "Whenever a creature attacks one of your opponents, that player loses 1 life.",
    )],
    ..oracle::CALCULATING_LICH
};
