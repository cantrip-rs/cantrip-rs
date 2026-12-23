use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

/// "Regenerate each creature you control" (CR 701.19a): the creatures its controller controls as it resolves each get a
/// shield. This creature was sacrificed for the cost, so it is not among them.
fn regenerate_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<_> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            regenerate::permanent(g, item.object, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::gain_life(g, item, 4), "When this creature enters, you gain 4 life."),
        ability(
            cost("{G}{W}").and(SACRIFICE_THIS),
            regenerate_each_creature_you_control,
            "{G}{W}, Sacrifice this creature: Regenerate each creature you control.",
        ),
    ],
    ..oracle::LOXODON_HIERARCH
};
