use cantrip_api::*;
use cantrip_mechanics::{embalm, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[embalm::ability(
        mana("{4}{W}{U}"),
        "Embalm {4}{W}{U} ({4}{W}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Bird Warrior with no mana cost. Embalm only as a sorcery.)",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creature_tokens,
        statics::have_flying_and_vigilance,
        "Creature tokens you control have flying and vigilance.",
    )],
    ..oracle::AVEN_WIND_GUIDE
};
