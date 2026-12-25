use cantrip_api::*;
use cantrip_mechanics::triggers::creature_you_control_deals_combat_damage_to_player;
use cantrip_mechanics::{bloodrush, effects, graveyards};
use cantrip_oracle as oracle;

/// "You may pay {3}. If you do, return this card to your hand."
fn pay_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_return_this_to_hand(g, item, cost("{3}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bloodrush::ability(
            mana("{1}{R}"),
            effects::target_creature_gets::<3, 1>,
            "Bloodrush \u{2014} {1}{R}, Discard this card: Target attacking creature gets +3/+1 until end of turn.",
        ),
        // "One or more creatures ... deal combat damage to a player" (CR 603.2c): one trigger for each player the batch damaged.
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player),
            pay_to_return,
            "Whenever one or more creatures you control deal combat damage to a player, if this card is in your graveyard, you may pay {3}. If you do, return this card to your hand.",
        )
        .condition(graveyards::this_card_is_in_your_graveyard)
        .sums_per_subject()
        // It is about this card in the graveyard, and returns it from there (CR 113.6b, 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::PYREWILD_SHAMAN
};
