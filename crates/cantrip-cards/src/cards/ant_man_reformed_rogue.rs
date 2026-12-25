use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Each ability is its own trigger of one spell cast (CR 603.2c). The color is read from the spell as it stands on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Green as u8 }>),
            effects::this_gets_and_gains_trample::<1, 0>,
            "Whenever you cast a green spell, Ant-Man gets +1/+0 and gains trample until end of turn.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::this_gets_and_cant_be_blocked_this_turn::<-1, 0>,
            "Whenever you cast a blue spell, Ant-Man gets -1/-0 until end of turn and can't be blocked this turn.",
        ),
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, effects::draw_a_card, "Whenever Ant-Man deals combat damage to a player, draw a card."),
    ],
    ..oracle::ANT_MAN_REFORMED_ROGUE
};
