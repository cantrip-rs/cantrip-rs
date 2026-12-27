use cantrip_api::*;
use cantrip_mechanics::{another_untapped_creature_you_control, effects, triggers, typecycling};
use cantrip_oracle as oracle;

const TAP_TWO: Question = Question::new(
    "TapPermanent",
    "tap two other untapped creatures you control?",
    "Tidal Terror can't be blocked this turn if you do",
    "Tap two",
    "Don't tap",
);

/// "You may tap two other untapped creatures you control. If you do, this creature can't be blocked this turn" (CR 118.12, 509.1b): a
/// player with fewer than two such creatures can't pay and isn't asked. Summoning sick creatures may be tapped, since the cost is not
/// their {T} symbol (CR 302.6).
fn may_tap_two_to_be_unblockable(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::tap_untapped(2, another_untapped_creature_you_control), &TAP_TWO)? {
        effects::this_cant_be_blocked_this_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            may_tap_two_to_be_unblockable,
            "Whenever this creature attacks, you may tap two other untapped creatures you control. If you do, this creature can't be blocked this turn.",
        ),
        typecycling::ability(Subtype::Island, mana("{2}"), "Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)"),
    ],
    ..oracle::TIDAL_TERROR
};
