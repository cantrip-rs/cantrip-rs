use cantrip_api::*;
use cantrip_mechanics::{effects, party, targets, triggers};
use cantrip_oracle as oracle;

/// "Draw a card, then discard a card. If you have a full party, instead draw three cards" (CR 121.1, 701.9, 700.8c): the party is
/// read as the ability resolves (CR 608.2h). With a full party there is no discard.
fn draw_then_discard_or_draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if party::full(g, item.controller) {
        g.draw(item.controller, 3);
        Ok(())
    } else {
        effects::draw_then_discard::<1, 1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{U}, {T}: Another target creature you control can't be blocked this turn" (CR 602.2, 509.1b).
        ability(cost("{U}, {T}"), effects::target_creature_cant_be_blocked_this_turn, "{U}, {T}: Another target creature you control can't be blocked this turn.")
            .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        // One trigger for the whole batch of combat damage, however many creatures and players (CR 510.2, 603.2c).
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            draw_then_discard_or_draw_three,
            "Whenever one or more creatures you control deal combat damage to one or more players, draw a card, then discard a card. If you have a full party, instead draw three cards.",
        )
        .once_per_batch(),
    ],
    ..oracle::THE_DESTINED_THIEF
};
