use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{effects, hand, tokens};
use cantrip_oracle as oracle;

/// "Draw a card. If the discarded card was a creature card, amass Orcs 1." (CR 701.9a, 121.1): the draw first, then the card
/// discarded as the cost is read as it was discarded (its discard is cost part 1, after the {T}), and only a creature card
/// amasses.
fn draw_then_amass_if_discarded_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    let creature = g
        .history()
        .ability_cost_objects(item.serial, CostPart(1))
        .filter_map(|card| g.obj(card).became)
        .any(|card| hand::discarded_chars(g, card).is_some_and(|chars| chars.is(CardType::Creature)));
    if creature {
        amass_orcs::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(discard_cards(1)),
        draw_then_amass_if_discarded_creature,
        "{T}, Discard a card: Draw a card. If the discarded card was a creature card, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)",
    )],
    ..oracle::MORIA_SCAVENGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
