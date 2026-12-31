use cantrip_api::*;
use cantrip_api::select::{set_part, Choice, LargestFn, Part, SelectFn, Verdict};
use cantrip_mechanics::statics::{itself, plus_one_per_card_type_in_your_graveyard};
use cantrip_mechanics::{effects, select, targets};
use cantrip_oracle as oracle;

/// "Each opponent loses life equal to the sacrificed creature's power" (CR 119.3, 608.2h): the power the sacrificed creature last had
/// on the battlefield, read from this activation's cost (`Query::cost_objects`); a power of 0 or less loses no life.
fn each_opponent_loses_life_equal_to_the_sacrificed_creatures_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.cost_objects(item).first().and_then(|&sacrificed| g.chars(sacrificed).power).unwrap_or(0).max(0);
    g.each_opponent_loses_life(item.controller, power);
    Ok(())
}

/// Whether `id` may be the Swamp (`half` 0) or the Forest (`half` 1), the types read through the words of this card's text (CR 612.2).
fn fits(q: &dyn Query, source: ObjectId, id: ObjectId, half: usize) -> bool {
    q.chars(id).has_subtype(q.words(source).subtype([Subtype::Swamp, Subtype::Forest][half]))
}

fn swamp_or_forest(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    (0..2).any(|half| fits(q, asker.source, id, half))
}

fn swamp_and_forest(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_card_to_a_slot(choice, 2, |id, half| fits(q, choice.source, id, half))
}

fn largest_swamp_and_forest(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    select::largest_one_card_to_a_slot(choice, 2, |id, half| fits(q, choice.source, id, half))
}

/// "Sacrifice a Swamp and a Forest" (CR 118.3, 701.21a): one sacrifice of two lands, one of each type, a land of both types either
/// of them.
static A_SWAMP_AND_A_FOREST: Part = set_part(&(swamp_and_forest as SelectFn), &(largest_swamp_and_forest as LargestFn), 0, "a Swamp and a Forest");

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_per_card_type_in_your_graveyard::<{ CardType::Creature as u8 }>,
        "Jarad gets +1/+1 for each creature card in your graveyard.",
    )],
    abilities: &[
        ability(
            cost("{1}{B}{G}").and(sacrifice(1, targets::filters::another_creature)),
            each_opponent_loses_life_equal_to_the_sacrificed_creatures_power,
            "{1}{B}{G}, Sacrifice another creature: Each opponent loses life equal to the sacrificed creature's power.",
        ),
        ability(
            sacrifice_together(2, swamp_or_forest, &A_SWAMP_AND_A_FOREST),
            effects::return_this_to_hand,
            "Sacrifice a Swamp and a Forest: Return this card from your graveyard to your hand.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::JARAD_GOLGARI_LICH_LORD
};
