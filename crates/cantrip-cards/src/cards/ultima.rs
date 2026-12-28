use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all artifacts and creatures. End the turn." Every artifact and creature goes at once (CR 701.8a, 101.4), then
/// the turn ends (CR 725.1): the abilities their leaving triggered cease to exist with everything else waiting (725.1a),
/// and Ultima is exiled from the stack with every other spell and ability on it (725.1b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_of_two_types::<{ CardType::Artifact as u8 }, { CardType::Creature as u8 }>(g, item)?;
    g.end_the_turn()
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ULTIMA };
