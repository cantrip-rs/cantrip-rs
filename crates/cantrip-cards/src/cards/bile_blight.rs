use cantrip_api::*;
use cantrip_mechanics::{same_name, targets};
use cantrip_oracle as oracle;

/// "Target creature and all other creatures with the same name as that creature get -3/-3 until end of turn." (CR 201.2a,
/// 611.2c): the target and each other creature with its name, whoever controls it, as this resolves; a nameless creature
/// shares its name with none. They get it together (CR 608.2c). A target turned illegal stops the whole spell (CR 608.2b, the
/// ruling), so no other creature gets it either.
fn blight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let affected: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id == target || g.chars(id).is(CardType::Creature) && same_name(g, target, id))
        .collect();
    instruction(g, |g| {
        for id in affected {
            cantrip_mechanics::pump(g, item.object, id, -3, -3);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], blight), ..oracle::BILE_BLIGHT };
