use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Any number of target players each gain 6 life." (CR 115.1, 119.3): each target that is still legal gains 6, and one that is
/// not gains nothing (CR 608.2b).
fn target_players_each_gain_6_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for player in targets::legal_players(g, item) {
        g.gain_life(player, 6);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER)], target_players_each_gain_6_life),
    ..oracle::HUNTERS_FEAST
};
