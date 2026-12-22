use cantrip_api::*;
use cantrip_mechanics::embalm;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        block_allowance(1, "This creature can block an additional creature each combat."),
        embalm::ability(
            mana("{2}{W}"),
            "Embalm {2}{W} ({2}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Human Warrior with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::TRUEHEART_DUELIST
};
