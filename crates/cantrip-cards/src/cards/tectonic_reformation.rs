use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "Each land card in your hand has cycling {R}." (CR 702.29a, 613.1f): a land card in the hand of the player who controls this
/// Enchantment gets the granted cycling ability, as Jo Grant's historic cards do. The granted ability is this card's delayed
/// ability number 0.
fn land_card_in_your_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::hand(q.controller(source)) && so_far.is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::cycling(mana("{R}"), "Cycling {R}")],
    statics: &[static_ability(
        Layer::Ability,
        land_card_in_your_hand,
        statics::grant_delayed_ability,
        "Each land card in your hand has cycling {R}.",
    )
    .everywhere()],
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::TECTONIC_REFORMATION
};
