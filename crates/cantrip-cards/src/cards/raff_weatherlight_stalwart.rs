use cantrip_api::*;
use cantrip_mechanics::triggers::INSTANT_OR_SORCERY_YOU_CAST;
use cantrip_mechanics::{card_types, effects, untapped_you_control};
use cantrip_oracle as oracle;

const TAP_TWO: Question = Question::new(
    "TapPermanent",
    "tap two untapped creatures you control to draw a card?",
    "",
    "Tap two",
    "Don't tap",
);

/// "Whenever you cast an instant or sorcery spell, you may tap two untapped creatures you control. If you do, draw a card." (CR 118.12,
/// 608.2c): the tap is the choice made as this resolves; the card is drawn only if the two creatures were tapped.
fn may_tap_two_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::tap_untapped(2, untapped_you_control::<{ card_types(&[CardType::Creature]) }>), &TAP_TWO)? {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            INSTANT_OR_SORCERY_YOU_CAST,
            may_tap_two_to_draw,
            "Whenever you cast an instant or sorcery spell, you may tap two untapped creatures you control. If you do, draw a card.",
        ),
        ability(
            cost("{3}{W}{W}"),
            effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Vigilance]).0 }>,
            "{3}{W}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn.",
        ),
    ],
    ..oracle::RAFF_WEATHERLIGHT_STALWART
};
