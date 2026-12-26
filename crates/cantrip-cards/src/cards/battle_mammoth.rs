use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        foretell::ABILITY,
        triggered(
            when_asked(EventMask::BECAME_TARGET, triggers::permanent_you_control_targeted_by_an_opponent),
            effects::may_draw_a_card,
            "Whenever a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card.",
        ),
    ],
    foretell: Some(mana("{2}{G}{G}")),
    ..oracle::BATTLE_MAMMOTH
};
