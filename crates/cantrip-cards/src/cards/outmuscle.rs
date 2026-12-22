use cantrip_api::*;
use cantrip_mechanics::{effects, fight, spent, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control, then it fights target creature you don't control." (CR 122.1, 701.14)
///
/// "Adamant — If at least three green mana was spent to cast this spell, the creature you control gains indestructible until end of turn."
/// (CR 207.2c, 702.12b): before the damage of the fight is judged, which waits until the spell has resolved (CR 704.3), and with no fight
/// too, when the other creature is no longer a legal target (CR 608.2b).
fn counter_fight_then_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::plus_one_counters_on_first_target_then_it_fights_second::<1>(g, item)?;
    if spent::three::<{ Mana::G as u8 }>(g, item.object) && let Some(creature) = targets::object(g, item, 0) {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Indestructible);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], counter_fight_then_indestructible),
    ..oracle::OUTMUSCLE
};
