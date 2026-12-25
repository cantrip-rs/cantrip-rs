use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player loses 3 life. You gain 3 life and create three 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice
/// this token: Add {C}."" (CR 119.3, 119.1, 111.1, 608.2c): the target loses 3 life, then the caster gains 3 life and the three
/// Spawn are made under the caster's control, in that order, as the spell resolves.
fn target_player_loses_3_you_gain_3_and_three_spawns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life::<3>(g, item)?;
    g.end_sentence();
    effects::gain_life_amount::<3>(g, item)?;
    tokens::create_eldrazi_spawns::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_loses_3_you_gain_3_and_three_spawns),
    ..oracle::ESSENCE_FEED
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
