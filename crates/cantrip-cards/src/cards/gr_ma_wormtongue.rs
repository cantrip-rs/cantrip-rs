use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::statics::opponents_cant_gain_life;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player loses 1 life. If the sacrificed creature was legendary, amass Orcs 2." (CR 119.3, 205.4a, 608.2h): the creature
/// chosen for the cost is read as it last was on the battlefield, not as the card in the graveyard (the ruling).
fn lose_life_and_amass_for_a_legend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life::<1>(g, item)?;
    if g.cost_objects(item).first().is_some_and(|&creature| g.chars(creature).supertypes.legendary) {
        amass_orcs::<2>(g, item)?;
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[opponents_cant_gain_life],
    abilities: &[ability(
        TAP.and(sacrifice(1, targets::filters::another_creature)),
        lose_life_and_amass_for_a_legend,
        "{T}, Sacrifice another creature: Target player loses 1 life. If the sacrificed creature was legendary, amass Orcs 2.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::GR_MA_WORMTONGUE
};
