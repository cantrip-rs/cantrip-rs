use cantrip_api::*;
use cantrip_mechanics::statics::{itself, plus_one_per_card_type_in_your_graveyard};
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Each opponent loses life equal to the sacrificed creature's power" (CR 119.3, 608.2h): the power the sacrificed creature last had
/// on the battlefield, read from this activation's cost (`Query::cost_objects`); a power of 0 or less loses no life.
fn each_opponent_loses_life_equal_to_the_sacrificed_creatures_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.cost_objects(item).first().and_then(|&sacrificed| g.chars(sacrificed).power).unwrap_or(0).max(0);
    g.each_opponent_loses_life(item.controller, power);
    Ok(())
}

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
            sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Swamp) }>).and(sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Forest) }>)),
            effects::return_this_to_hand,
            "Sacrifice a Swamp and a Forest: Return this card from your graveyard to your hand.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::JARAD_GOLGARI_LICH_LORD
};
