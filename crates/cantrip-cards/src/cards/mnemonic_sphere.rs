use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{U}, Sacrifice this artifact: Draw two cards." (CR 602.1a, 701.21a): the sacrifice of this artifact is part of the cost.
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

/// "Channel — {U}, Discard this card: Draw a card." (CR 207.2c, 602.1a): the ability works from the hand, where the card is
/// discarded as part of its cost; on the battlefield the card has only the sacrifice ability.
fn draw_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{U}").and(SACRIFICE_THIS), draw_two, "{1}{U}, Sacrifice this artifact: Draw two cards."),
        ability(cost("{U}").and(DISCARD_THIS), draw_one, "Channel \u{2014} {U}, Discard this card: Draw a card.").from(ZoneKind::Hand),
    ],
    ..oracle::MNEMONIC_SPHERE
};
