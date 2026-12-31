use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, hand, targets};
use cantrip_oracle as oracle;

/// "{U}, {T}: Draw two cards." (CR 602.2, 121.1): the {U} and the {T} are both paid on activation; the draw happens on resolution.
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    Ok(())
}

/// "{R}, {T}, Discard a card: This creature deals damage to target creature equal to the discarded card's mana value." (CR 602.2,
/// 701.9a): the discard is cost part 1, after the {T} (part 0). The damage is the mana value the discarded card has where it went
/// (CR 202.3), read as it was discarded; 0 when that is undefined (CR 202.3, 701.9c). The source is this creature (CR 120.3).
fn discard_to_deal_damage_equal_to_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = hand::cards_discarded_to_pay(g, item, CostPart(1));
    let amount = discarded.first().map(|(card, _)| g.mana_value(*card)).unwrap_or(0);
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}").and(TAP), draw_two, "{U}, {T}: Draw two cards."),
        ability(cost("{R}").and(TAP).and(discard_cards(1)), discard_to_deal_damage_equal_to_its_mana_value, "{R}, {T}, Discard a card: This creature deals damage to target creature equal to the discarded card's mana value.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::MERCURIAL_CHEMISTER
};
