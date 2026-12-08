use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, triggers::ANOTHER_CREATURE_ENTERS};
use cantrip_oracle as oracle;

const GAIN_LIFE: Question = Question::new("GainLife", "gain 1 life?", "", "Gain 1 life", "Don't gain life").amount(1);

/// "... you may gain 1 life." (CR 119.3): asked of this ability's controller as it resolves.
fn may_gain_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&GAIN_LIFE))? {
        g.gain_life(item.controller, 1);
    }
    Ok(())
}

/// "Whenever another creature enters, you may gain 1 life." Any player's creature, once for each (CR 603.2c); a creature
/// entering with this one triggers it, since the newcomers are checked too (CR 603.6a), and this creature's own entering does not.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(ANOTHER_CREATURE_ENTERS, may_gain_1_life, "Whenever another creature enters, you may gain 1 life.")],
    ..oracle::SOULS_ATTENDANT
};
