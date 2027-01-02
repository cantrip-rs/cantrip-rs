use cantrip_api::*;
use cantrip_mechanics::{goyf, lands, pump, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of card types among cards
/// in all graveyards." X is counted as the ability resolves (CR 608.2h), and the pump is on the attacking creature (CR 611.2a).
fn it_gets_plus_x_plus_x_for_the_card_types_in_all_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let x = goyf::card_types_in_all_graveyards(g.state(), |card| g.chars(card)) as i32;
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_you_control_attacks_alone),
        it_gets_plus_x_plus_x_for_the_card_types_in_all_graveyards,
        "Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of card types among cards in all graveyards.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Lhurgoyf) }>,
        statics::have_trample,
        "Lhurgoyf creatures you control have trample.",
    )],
    ..oracle::ALTAR_OF_THE_GOYF
};
