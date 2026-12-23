use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "{3}, {T}, Sacrifice another creature: Draw cards equal to the sacrificed creature's toughness, then discard cards equal to its
/// power" (CR 701.9, 121.1): the sacrificed creature as it last existed, as `effects::draw_sacrificed_creatures_power_then_discard`
/// reads its power.
fn draw_sacrificed_creatures_toughness_then_discard_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (toughness, power) = g.cost_objects(item).first().map_or((0, 0), |&creature| {
        let chars = g.chars(creature);
        (chars.toughness.unwrap_or(0).max(0) as u32, chars.power.unwrap_or(0).max(0) as u32)
    });
    effects::player_draws_then_discards(g, item.controller, item.object, toughness, power)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP).and(sacrifice(1, targets::filters::another_creature)),
        draw_sacrificed_creatures_toughness_then_discard_its_power,
        "{3}, {T}, Sacrifice another creature: Draw cards equal to the sacrificed creature's toughness, then discard cards equal to its power.",
    )],
    damage_by_toughness: &[statics::creature_you_control],
    attacks_despite_defender: &[statics::creature_you_control_attacks_despite_defender],
    ..oracle::FELOTHAR_THE_STEADFAST
};
