use cantrip_api::*;
use cantrip_mechanics::{double, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Double the power and toughness of each creature you control until end of turn" (CR 701.10a-c, 611.2c): the creatures its
/// controller has as the ability resolves, each one's power and toughness read then and fixed.
fn double_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    double::power_and_toughness_of_each(g, item.object, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_BEGINNING_OF_COMBAT,
            double_each_creature_you_control,
            "At the beginning of each combat, double the power and toughness of each creature you control until end of turn.",
        ),
        ability(
            // The Phyrexian symbols are paid with {G} or 2 life each (CR 107.4f); the sacrifices are a cost (CR 602.2b).
            cost("{G/P}{G/P}").and(sacrifice(2, targets::filters::another_creature)),
            // "Put an indestructible counter on Zopandrel." (CR 122.1b): nothing once it has left the battlefield (CR 400.7).
            effects::counters_on_self::<{ CounterKind::Indestructible as usize }, 1>,
            "{G/P}{G/P}, Sacrifice two other creatures: Put an indestructible counter on Zopandrel. ({G/P} can be paid with either {G} or 2 life.)",
        ),
    ],
    ..oracle::ZOPANDREL_HUNGER_DOMINUS
};
