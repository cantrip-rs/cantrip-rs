use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt this turn to up to two target creatures" (CR 615.1, 611.2a): the prevention about each target
/// still legal as the spell resolves (CR 608.2b), the card's first granted prevention (any damage).
fn prevent_all_to_each_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for slot in 0..item.target_count as usize {
            if let Some(creature) = targets::object(g, item, slot) {
                prevention::this_turn(g, item, Target::Object(creature), 0, Shield::All);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], prevent_all_to_each_target_creature),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt this turn to up to two target creatures.")],
    ..oracle::REDEEM
};
