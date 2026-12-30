use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "{T}: You gain 1 life. Then if you have at least 10 life more than your starting life total, transform this artifact." (CR 608.2c,
/// 701.27a): the life is gained first, then the condition is checked as the ability resolves.
fn gain_one_then_transform_at_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    g.end_sentence();
    if statics::player_life_above_starting_life(g.state(), item.controller) >= 10 {
        effects::transform_self(g, item)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_player_loses_life::<5>, "{T}: Target player loses 5 life.").targets(&[targets::PLAYER])],
    ..oracle::CHALICE_OF_DEATH
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, gain_one_then_transform_at_ten, "{T}: You gain 1 life. Then if you have at least 10 life more than your starting life total, transform this artifact.")],
    back: Some(&BACK),
    ..oracle::CHALICE_OF_LIFE
};
