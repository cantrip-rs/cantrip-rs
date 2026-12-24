use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::each_opponent_sacrifices;
use cantrip_oracle as oracle;

/// "{2}{B}, Sacrifice a creature: Each other player sacrifices a creature." (CR 701.21a, 101.4): each opponent chooses in
/// turn order, all sacrificed together.
fn each_other_player_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))
}

/// "{2}{R}, Sacrifice an artifact: Each other player sacrifices an artifact."
fn each_other_player_sacrifices_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Artifact))
}

/// "{2}{G}, Sacrifice an enchantment: Each other player sacrifices an enchantment."
fn each_other_player_sacrifices_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Enchantment))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{B}").and(sacrifice(1, filters::creature)),
            each_other_player_sacrifices_a_creature,
            "{2}{B}, Sacrifice a creature: Each other player sacrifices a creature.",
        ),
        ability(
            cost("{2}{R}").and(sacrifice(1, filters::artifact)),
            each_other_player_sacrifices_an_artifact,
            "{2}{R}, Sacrifice an artifact: Each other player sacrifices an artifact.",
        ),
        ability(
            cost("{2}{G}").and(sacrifice(1, filters::enchantment)),
            each_other_player_sacrifices_an_enchantment,
            "{2}{G}, Sacrifice an enchantment: Each other player sacrifices an enchantment.",
        ),
    ],
    ..oracle::SHATTERGANG_BROTHERS
};
