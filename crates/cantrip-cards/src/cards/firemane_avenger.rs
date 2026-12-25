use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature deals 3 damage to any target and you gain 3 life" (CR 120.3, 119.3): one instruction, the life after the damage.
fn three_damage_and_three_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 3, 3)
}

/// "Whenever this creature and at least two other creatures attack, this creature deals 3 damage to any target and you gain 3 life."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        three_damage_and_three_life,
        "Whenever this creature and at least two other creatures attack, this creature deals 3 damage to any target and you gain 3 life.",
    )
    .targets(&[targets::ANY])],
    ..oracle::FIREMANE_AVENGER
};
