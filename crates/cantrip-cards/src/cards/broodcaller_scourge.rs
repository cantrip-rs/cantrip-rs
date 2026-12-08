use cantrip_api::*;
use cantrip_mechanics::triggers::subtype_you_control_deal_combat_damage_to_player;
use cantrip_mechanics::{hand, lands, targets};
use cantrip_oracle as oracle;

/// "You may put a permanent card with mana value less than or equal to that damage from your hand onto the battlefield."
/// "That damage" is the sum the trigger carried from its events (`matched_damage_amount`, CR 603.2c), so it does not change
/// before the ability resolves; one permanent card (CR 110.4a), the hand shown whole, "up to one". Its mana value is
/// `Query::mana_value` (X is 0 in a hand, CR 107.3g).
fn put_a_permanent_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let damage = item.matched_damage_amount();
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, c| {
        targets::is_permanent_card(&g.chars(c)) && g.mana_value(c) <= damage
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Dragon) }>),
        put_a_permanent_card,
        "Whenever one or more Dragons you control deal combat damage to a player, you may put a permanent card with mana value less than or equal to that damage from your hand onto the battlefield.",
    )
    .sums_per_subject()
    .damage_amount()],
    ..oracle::BROODCALLER_SCOURGE
};
