use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to target creature that was dealt damage this turn. When that creature dies this turn, flip this
/// creature." (CR 603.7b, 608.2c): the creature is watched once it has been dealt the damage. One dealt lethal damage dies only as
/// state-based actions are next checked (CR 704.3), after this has resolved, so it is seen.
fn damage_and_watch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<1>(g, item)?;
    g.end_sentence();
    delayed::this_turn_watching_target_0(g, item)
}

pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(TAP, effects::damage_first_target::<4>, "{T}: Goka deals 4 damage to target creature that was dealt damage this turn.")
        .targets(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN])],
    ..oracle::GOKA_THE_UNJUST
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, damage_and_watch,
        "{T}: This creature deals 1 damage to target creature that was dealt damage this turn. When that creature dies this turn, flip this creature.")
        .targets(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN])],
    delayed: &[triggered(triggers::THIS_DIES, effects::flip_self, "When that creature dies this turn, flip this creature.")],
    flip: Some(&FLIPPED),
    ..oracle::INITIATE_OF_BLOOD
};
