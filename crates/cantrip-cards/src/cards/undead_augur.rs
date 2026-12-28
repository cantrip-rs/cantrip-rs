use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Zombie you control dies, you draw a card and lose 1 life." (CR 603.10a, 700.4, 121.1, 119.3):
/// looked back on, so Zombies dying together with this one, this one included, each trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Zombie) }>),
        effects::draw_a_card_and_lose_1_life,
        "Whenever this creature or another Zombie you control dies, you draw a card and lose 1 life.",
    )],
    ..oracle::UNDEAD_AUGUR
};
