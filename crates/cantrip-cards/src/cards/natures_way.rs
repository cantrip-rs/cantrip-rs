use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains vigilance and trample until end of turn. It deals damage equal to its power to target
/// creature you don't control." (CR 608.2b, 608.2c): the creature gains them though the other target is gone, and no damage is
/// dealt if either is (ruling 2016-09-20).
fn natures_way(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        instruction(g, |g| {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        });
    }
    g.end_sentence();
    fight::targets_bite(g, item, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], natures_way),
    ..oracle::NATURES_WAY
};
