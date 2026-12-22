use cantrip_api::*;
use cantrip_mechanics::{mana, select};
use cantrip_oracle as oracle;

/// "Reveal any number of creature cards with power 5 or greater from your hand. Add {G} for each card revealed this way."
fn add_for_big_creatures(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    mana::reveal_from_hand_and_add_for_each(g, asker, select::creature_cards(select::ANY_NUMBER).with(select::power_at_least(5)), Mana::G, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(add_for_big_creatures), "{T}: Reveal any number of creature cards with power 5 or greater from your hand. Add {G} for each card revealed this way.")],
    ..oracle::SACELLUM_GODSPEAKER
};
