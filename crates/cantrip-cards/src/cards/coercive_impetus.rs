use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 and is goaded" (CR 701.15): the goader is this Aura's controller (CR 701.15b), read through
/// `attach::attached_to_it`. "Whenever enchanted creature attacks, you draw a card and lose 1 life" is the draw-and-lose effect
/// every card that draws and loses 1 life shares.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when(EventMask::ATTACKS, triggers::equipped_creature_attacks),
        effects::draw_a_card_and_lose_1_life,
        "Whenever enchanted creature attacks, you draw a card and lose 1 life.",
    )],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    goads: &[attach::attached_to_it],
    ..oracle::COERCIVE_IMPETUS
};
