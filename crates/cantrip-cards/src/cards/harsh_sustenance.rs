use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Harsh Sustenance deals X damage to any target and you gain X life, where X is the number of creatures you control." (CR 120.3,
/// CR 119.3, CR 608.2h): X is counted once, as the spell resolves, over the creatures its controller controls then.
fn damage_and_gain_by_creature_count(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .count() as u32;
    effects::damage_target_and_gain_life(g, item, x, x as i32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], damage_and_gain_by_creature_count), ..oracle::HARSH_SUSTENANCE };
