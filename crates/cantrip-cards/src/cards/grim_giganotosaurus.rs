use cantrip_api::*;
use cantrip_mechanics::{monstrosity, triggers};
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each creature with power 4 or greater your opponents control." Read as the
/// ability is activated (CR 601.2f, 602.2b): the creatures of every opponent of the activating player, as the layers have made
/// them now, each one counted once. Generic mana only (CostDelta::less never takes a colored symbol). Power is read through
/// the layers, so an opponent's creature without a power (not a creature, or a creature with no power) never counts.
fn cheaper_per_big_opposing_creature(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let big = q
        .state()
        .opponents(asker.controller)
        .flat_map(|opponent| q.permanents_of(opponent))
        .filter(|&id| q.chars(id).is(CardType::Creature) && q.chars(id).power.is_some_and(|power| power >= 4))
        .count();
    CostDelta::less(big as u32)
}

/// "When this creature becomes monstrous, destroy all artifacts and creatures other than this creature." Every such permanent,
/// whoever controls it, is destroyed together (CR 701.8a). This creature is kept: it is the one that just became monstrous,
/// and it is found from the trigger's source, not from its power or characteristics.
fn destroy_all_artifacts_and_creatures_but_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != item.object && (g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Creature)))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

const MONSTROSITY: &str = "{10}{B}{G}: Monstrosity 10. This ability costs {1} less to activate for each creature with power 4 or greater your opponents control. (If this creature isn't monstrous, put ten +1/+1 counters on it and it becomes monstrous.)";
const DESTROY: &str = "When this creature becomes monstrous, destroy all artifacts and creatures other than this creature.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{10}{B}{G}"), monstrosity::monstrosity_of_this::<10>, MONSTROSITY).cost_change(cheaper_per_big_opposing_creature),
        triggered(triggers::THIS_BECOMES_MONSTROUS, destroy_all_artifacts_and_creatures_but_this, DESTROY),
    ],
    ..oracle::GRIM_GIGANOTOSAURUS
};
