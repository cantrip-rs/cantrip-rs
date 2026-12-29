use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. You gain 1 life for each attacking creature you control." (CR 611.2a, 119.3):
/// the attacking creatures are counted as the spell resolves, after the +2/+2 is applied, and with none attacking you gain
/// nothing. With its target gone the spell does nothing (CR 608.2b).
fn target_creature_gets_two_two_and_you_gain_life_for_each_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 2>(g, item)?;
    g.end_sentence();
    let attackers = g.permanents_of(item.controller).into_iter().filter(|&id| g.is_attacking(id) && g.chars(id).is(CardType::Creature)).count();
    effects::gain_life(g, item, attackers as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_creature_gets_two_two_and_you_gain_life_for_each_attacker),
    ..oracle::TAKE_HEART
};
