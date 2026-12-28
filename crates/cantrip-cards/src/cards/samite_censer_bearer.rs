use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Prevent the next 1 damage that would be dealt to each creature you control this turn" (CR 615.11): a shield of 1 on each
/// creature the ability's controller controls as it resolves. The Censer-Bearer was sacrificed as the cost, so it is not one of
/// them; a creature that comes under their control later this turn is not shielded.
fn shield_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // One instruction (CR 608.2c): the shields on "each creature" are one "each", judged together.
    g.one_instruction(&mut |g| {
        for creature in g.permanents_of(item.controller) {
            if g.chars(creature).is(CardType::Creature) {
                prevention::this_turn(g, item, Target::Object(creature), 0, Shield::Next(1));
            }
        }
        Ok(())
    })
}

/// "{W}, Sacrifice this creature: ..." - the mana and the sacrifice are both paid as the cost (CR 118.3, 602.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(SACRIFICE_THIS),
        shield_each_creature,
        "{W}, Sacrifice this creature: Prevent the next 1 damage that would be dealt to each creature you control this turn.",
    )],
    granted_preventions: &[prevention::ANY_DAMAGE
        .text("Prevent the next 1 damage that would be dealt to each creature you control this turn.")],
    ..oracle::SAMITE_CENSER_BEARER
};
