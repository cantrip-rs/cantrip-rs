use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +1/+2 until end of turn. You gain 2 life." (CR 611.2a, 119.3, 608.2b): with no target chosen
/// the spell still resolves and gains the life, and so it does with one of two targets still legal; with every chosen target illegal it
/// does not resolve.
fn up_to_two_target_creatures_get_one_two_and_you_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get::<1, 2>(g, item)?;
    g.end_sentence();
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], up_to_two_target_creatures_get_one_two_and_you_gain_two),
    ..oracle::TANDEM_TACTICS
};
