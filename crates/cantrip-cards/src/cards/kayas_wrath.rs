use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all creatures. You gain life equal to the number of creatures you controlled that were destroyed this way." (CR
/// 701.8a, 119.3, 608.2h): one destroy event, then the life for each creature that left in it and was yours as it last existed,
/// a token too. An indestructible or regenerated one did not leave, and an Aura an umbra armor destroys instead is no creature.
fn destroy_all_and_gain_for_yours(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let destroyed = g.destroy_all(&creatures);
    let yours = destroyed.permanents().iter().filter(|&&id| g.chars(id).is(CardType::Creature) && g.controller(id) == item.controller).count();
    g.end_sentence();
    g.gain_life(item.controller, yours as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_and_gain_for_yours), ..oracle::KAYAS_WRATH };
